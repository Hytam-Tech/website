use std::{path::PathBuf, sync::Arc};

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use content::load_from_dir;
use http_body_util::BodyExt;
use leptos::prelude::LeptosOptions;
use tower::ServiceExt;
use web_server::{
    github::RepoService,
    routes::{AppState, build_router},
};

fn test_app_with_burst(rate_limit_burst: u32) -> axum::Router {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let bundle = Arc::new(load_from_dir(&root.join("data")).expect("data dir should load"));
    let allowed_handles = bundle.members.iter().map(|m| m.github.clone()).collect();
    let repos = Arc::new(RepoService::offline_only(
        bundle.fallback_repos.clone(),
        allowed_handles,
        bundle.contributing_html.clone(),
        bundle.security_html.clone(),
    ));
    let leptos_options = LeptosOptions::builder()
        .output_name("hytam-website")
        .site_root("target/site")
        .site_pkg_dir("pkg")
        .build();
    let state = AppState {
        leptos_options,
        content: bundle,
        repos,
        base_url: "https://hytam.tech".to_string(),
        rate_limit_burst,
    };
    build_router(state, &root.join("assets"))
}

fn test_app() -> axum::Router {
    test_app_with_burst(60)
}

async fn get_text(app: axum::Router, uri: &str) -> (StatusCode, http::HeaderMap, String) {
    let resp = app
        .oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = resp.status();
    let headers = resp.headers().clone();
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        headers,
        String::from_utf8_lossy(&bytes).into_owned(),
    )
}

#[tokio::test]
async fn healthz_returns_ok_and_security_headers() {
    let (status, headers, body) = get_text(test_app(), "/healthz").await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("\"status\":\"ok\""));
    assert!(body.contains("\"members_loaded\":9"));
    assert_eq!(headers.get("x-frame-options").unwrap(), "DENY");
    assert_eq!(headers.get("x-content-type-options").unwrap(), "nosniff");
    assert!(headers.contains_key("content-security-policy"));
}

#[tokio::test]
async fn ssr_routes_render_tmux_shell() {
    for route in [
        "/",
        "/members",
        "/repos",
        "/about",
        "/memes",
        "/contribute",
        "/security",
    ] {
        let (status, _, body) = get_text(test_app(), route).await;
        assert_eq!(status, StatusCode::OK, "route {route} failed");
        assert!(body.contains("theme-hytam"));
        assert!(body.contains("[hytam]"));
    }

    let (_, _, home) = get_text(test_app(), "/").await;
    assert!(home.contains("Rusdi On TOP!"));
    assert!(home.contains("0:home"));
}

#[tokio::test]
async fn ssr_renders_virtual_keys_and_marks_active_window() {
    let (_, _, body) = get_text(test_app(), "/repos").await;
    // Touch/mouse users need the tmux prefix without a keyboard.
    assert!(body.contains("[ ^B ]"));
    assert!(body.contains("aria-label=\"Buka command palette\""));
    // Overlays stay closed until the client arms them.
    assert!(!body.contains("tmux-overlay"));
    assert!(!body.contains("tmux-hints"));
    // The window tab for the current URL is flagged for assistive tech.
    // The status bar comes last in the document; earlier hits are the page title and heading.
    let tab_start = body.rfind("2:repos").expect("repos tab rendered");
    let tab_head = &body[tab_start.saturating_sub(300)..tab_start];
    assert!(
        tab_head.contains("aria-current=\"page\""),
        "active tab not flagged: {tab_head}"
    );
}

#[tokio::test]
async fn static_css_and_robots_served() {
    let (css_status, _, css_body) = get_text(test_app(), "/style/main.css").await;
    assert_eq!(css_status, StatusCode::OK);
    assert!(css_body.contains(".theme-gruvbox"));

    let (robots_status, _, robots_body) = get_text(test_app(), "/robots.txt").await;
    assert_eq!(robots_status, StatusCode::OK);
    assert!(robots_body.contains("Sitemap:"));
}

#[tokio::test]
async fn members_page_lists_all_nine_owners_and_supports_filter_and_detail() {
    let (status, _, body) = get_text(test_app(), "/members").await;
    assert_eq!(status, StatusCode::OK);
    for handle in [
        "Adibayuluthfiansyah",
        "aw4e",
        "aydinsak",
        "dasbasic",
        "Dawnistrator",
        "Faarrel",
        "luciaans",
        "NoviHe",
        "ScaredChallenger",
    ] {
        assert!(body.contains(handle), "missing member {handle}");
    }
    assert!(body.contains("cat profile.txt"));

    let (detail_status, _, detail_body) = get_text(test_app(), "/members/luciaans").await;
    assert_eq!(detail_status, StatusCode::OK);
    assert!(detail_body.contains("Lucians K."));
    assert!(detail_body.contains("https://github.com/luciaans.png?size=128"));
    assert!(detail_body.contains("gh user view luciaans"));
    assert!(detail_body.contains("heatmap-grid"));

    let (filter_status, _, filter_body) = get_text(test_app(), "/members?q=aw4e").await;
    assert_eq!(filter_status, StatusCode::OK);
    assert!(filter_body.contains("Tasks: 9 owners, 9 running (1 shown)"));
    let tbody_start = filter_body.find("<tbody>").expect("htop tbody rendered");
    let tbody_end = filter_body[tbody_start..]
        .find("</tbody>")
        .expect("htop tbody closed");
    let tbody = &filter_body[tbody_start..tbody_start + tbody_end];
    assert!(tbody.contains("aw4e"));
    assert!(!tbody.contains("ScaredChallenger"));
}

#[tokio::test]
async fn repos_page_renders_fallback_repos_and_status() {
    let (status, _, body) = get_text(test_app(), "/repos").await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("git log --oneline"));
    assert!(body.contains("offline-fallback"));
    assert!(body.contains("https://github.com/Hytam-Tech/website"));
    assert!(body.contains(".github"));
}

#[tokio::test]
async fn theme_cookie_sets_ssr_html_class() {
    let resp = test_app()
        .oneshot(
            Request::builder()
                .uri("/")
                .header(http::header::COOKIE, "hytam_theme=gruvbox")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    let html = String::from_utf8_lossy(&bytes);
    assert!(html.contains("class=\"theme-gruvbox\""));
}

#[tokio::test]
async fn ssr_csp_header_matches_leptos_script_nonce() {
    let (status, headers, body) = get_text(test_app(), "/members").await;
    assert_eq!(status, StatusCode::OK);
    let csp = headers
        .get("content-security-policy")
        .expect("CSP header present")
        .to_str()
        .unwrap();
    let marker = "nonce=\"";
    let start = body.find(marker).expect("Leptos script nonce in HTML") + marker.len();
    let end = body[start..].find('"').expect("closing quote");
    let nonce = &body[start..start + end];
    assert!(
        csp.contains(&format!("'nonce-{nonce}'")),
        "CSP {csp} missing 'nonce-{nonce}'"
    );
    assert!(!csp.contains("'unsafe-inline'"));
}

#[tokio::test]
async fn phase6_about_memes_contribute_and_security_render() {
    let (about_st, _, about_body) = get_text(test_app(), "/about").await;
    assert_eq!(about_st, StatusCode::OK);
    assert!(about_body.contains("cat README.md"));
    assert!(about_body.contains("Hytam Tech"));

    let (memes_st, _, memes_body) = get_text(test_app(), "/memes").await;
    assert_eq!(memes_st, StatusCode::OK);
    assert!(memes_body.contains("tail -f /var/log/meme.log"));
    assert!(memes_body.contains("WHEN YAH JAGO NGODING"));

    let (cat_st, _, cat_body) = get_text(test_app(), "/memes?cat=borrow-checker").await;
    assert_eq!(cat_st, StatusCode::OK);
    let feed_start = cat_body
        .find("<ul class=\"meme-feed\"")
        .expect("meme feed rendered");
    let feed_end = cat_body[feed_start..]
        .find("</ul>")
        .expect("meme feed closed");
    let feed = &cat_body[feed_start..feed_start + feed_end];
    assert!(feed.contains("Nego Sama Borrow Checker"));
    assert!(!feed.contains("Mode Hemat Energi"));

    let (contrib_st, _, contrib_body) = get_text(test_app(), "/contribute").await;
    assert_eq!(contrib_st, StatusCode::OK);
    assert!(contrib_body.contains("Contributing"));
    assert!(contrib_body.contains("offline-fallback"));
    assert!(contrib_body.contains("issues/new"));

    let (sec_st, _, sec_body) = get_text(test_app(), "/security").await;
    assert_eq!(sec_st, StatusCode::OK);
    assert!(sec_body.contains("Security Policy"));
    assert!(sec_body.contains("offline-fallback"));
    assert!(sec_body.contains("advisories/new"));
}

#[tokio::test]
async fn seo_sitemap_og_skip_link_and_home_mascot_intact() {
    let (sm_status, sm_headers, sm_body) = get_text(test_app(), "/sitemap.xml").await;
    assert_eq!(sm_status, StatusCode::OK);
    assert!(
        sm_headers
            .get(http::header::CONTENT_TYPE)
            .unwrap()
            .to_str()
            .unwrap()
            .contains("application/xml")
    );
    assert!(sm_body.contains("https://hytam.tech/members/luciaans"));
    assert!(sm_body.contains("https://hytam.tech/security"));

    let (_, _, home_body) = get_text(test_app(), "/").await;
    assert!(home_body.contains("og:title"));
    assert!(home_body.contains("skip-link"));
    assert!(home_body.contains("/media/memes/hytam-mascot.png"));
}

#[tokio::test]
async fn rate_limiter_enforces_429_on_burst() {
    let app = test_app_with_burst(2);
    let r1 = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/healthz")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let r2 = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/healthz")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let r3 = app
        .oneshot(
            Request::builder()
                .uri("/healthz")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(r1.status(), StatusCode::OK);
    assert_eq!(r2.status(), StatusCode::OK);
    assert_eq!(r3.status(), StatusCode::TOO_MANY_REQUESTS);
}

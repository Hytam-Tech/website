use std::{path::PathBuf, sync::Arc};

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use content::load_from_dir;
use http_body_util::BodyExt;
use leptos::prelude::LeptosOptions;
use tower::ServiceExt;
use web_server::routes::{AppState, build_router};

fn test_app() -> axum::Router {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let bundle = Arc::new(load_from_dir(&root.join("data")).expect("data dir should load"));
    let leptos_options = LeptosOptions::builder()
        .output_name("hytam-website")
        .site_root("target/site")
        .site_pkg_dir("pkg")
        .build();
    let state = AppState {
        leptos_options,
        content: bundle,
    };
    build_router(state, &root.join("assets"))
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
        assert!(body.contains("theme-tokyo-night"));
        assert!(body.contains("[hytam]"));
    }

    let (_, _, home) = get_text(test_app(), "/").await;
    assert!(home.contains("Rust On TOP!"));
    assert!(home.contains("0:home"));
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

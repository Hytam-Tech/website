use std::{path::Path, sync::Arc};

use axum::{
    Json, Router,
    extract::{FromRef, State},
    http::header,
    middleware,
    response::IntoResponse,
    routing::get,
};
use content::ContentBundle;
use leptos::prelude::{LeptosOptions, provide_context};
use leptos_axum::{
    LeptosRoutes, file_and_error_handler, generate_route_list, handle_server_fns_with_context,
};
use serde::Serialize;
use tower_http::{compression::CompressionLayer, services::ServeDir, trace::TraceLayer};
use web_app::{
    App,
    pages::{
        contribute::DocFetcher, members::UserProfileFetcher, memes::MemesFetcher,
        repos::ReposFetcher,
    },
};

use crate::{
    embedded,
    github::RepoService,
    security::{add_security_headers, attach_rate_limit, shell_with_csp},
};

/// Shared application state injected into Axum handlers and Leptos routes.
#[derive(Clone)]
pub struct AppState {
    pub leptos_options: LeptosOptions,
    pub content: Arc<ContentBundle>,
    pub repos: Arc<RepoService>,
    pub base_url: String,
    pub rate_limit_burst: u32,
}

// Manual impl: axum's `FromRef` derive needs the `macros` feature, not worth a feature flag.
impl FromRef<AppState> for LeptosOptions {
    fn from_ref(state: &AppState) -> Self {
        state.leptos_options.clone()
    }
}

#[derive(Serialize)]
struct HealthResponse {
    status: &'static str,
    service: &'static str,
    members_loaded: usize,
    memes_loaded: usize,
    repos_cached: bool,
}

async fn healthz(State(state): State<AppState>) -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok",
        service: "hytam-website",
        members_loaded: state.content.members.len(),
        memes_loaded: state.content.memes.len(),
        repos_cached: state.repos.is_cached().await,
    })
}

async fn sitemap_xml(State(state): State<AppState>) -> impl IntoResponse {
    let base = &state.base_url;
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    for path in [
        "/",
        "/members",
        "/repos",
        "/about",
        "/gallery",
        "/contribute",
        "/security",
    ] {
        xml.push_str(&format!("  <url><loc>{base}{path}</loc></url>\n"));
    }
    for member in &state.content.members {
        xml.push_str(&format!(
            "  <url><loc>{base}/members/{}</loc></url>\n",
            member.github
        ));
    }
    xml.push_str("</urlset>\n");
    (
        [(header::CONTENT_TYPE, "application/xml; charset=utf-8")],
        xml,
    )
}

async fn robots_txt(State(state): State<AppState>) -> impl IntoResponse {
    let body = format!(
        "User-agent: *\nAllow: /\n\nSitemap: {}/sitemap.xml\n",
        state.base_url
    );
    ([(header::CONTENT_TYPE, "text/plain; charset=utf-8")], body)
}

/// Builds the full Axum router with SSR routes, static assets, `/healthz`, and middleware.
pub fn build_router(state: AppState, assets_dir: &Path) -> Router {
    let routes = generate_route_list(App);
    let leptos_options = state.leptos_options.clone();
    let burst = state.rate_limit_burst;
    let members = Arc::new(state.content.members.clone());
    let memes = Arc::new(state.content.memes.clone());
    let about_html = Arc::new(state.content.about_html.clone());
    let repo_svc = state.repos.clone();
    let repos_fetcher: ReposFetcher = Arc::new({
        let svc = repo_svc.clone();
        move || {
            let svc = svc.clone();
            Box::pin(async move { svc.get_repos().await })
        }
    });
    let profile_fetcher: UserProfileFetcher = Arc::new({
        let svc = repo_svc.clone();
        move |handle| {
            let svc = svc.clone();
            Box::pin(async move { svc.get_user_profile(&handle).await })
        }
    });
    let doc_fetcher: DocFetcher = Arc::new({
        let svc = repo_svc.clone();
        move |kind| {
            let svc = svc.clone();
            Box::pin(async move { svc.get_doc(kind).await })
        }
    });
    let memes_fetcher: MemesFetcher = Arc::new({
        let local = memes.clone();
        move || {
            let local = local.clone();
            Box::pin(async move {
                domain::MemesPayload {
                    memes: (*local).clone(),
                    source: domain::DataSourceStatus::Live,
                }
            })
        }
    });

    let provide_ctx = move || {
        provide_context(members.clone());
        provide_context(about_html.clone());
        provide_context(repos_fetcher.clone());
        provide_context(profile_fetcher.clone());
        provide_context(doc_fetcher.clone());
        provide_context(memes_fetcher.clone());
    };

    let mut router = Router::new()
        .route("/healthz", get(healthz))
        .route("/sitemap.xml", get(sitemap_xml))
        .route("/robots.txt", get(robots_txt))
        .route(
            "/api/{*fn_name}",
            get({
                let ctx = provide_ctx.clone();
                move |req| handle_server_fns_with_context(ctx.clone(), req)
            })
            .post({
                let ctx = provide_ctx.clone();
                move |req| handle_server_fns_with_context(ctx.clone(), req)
            }),
        );

    if assets_dir.join("style").is_dir() {
        router = router
            .nest_service("/style", ServeDir::new(assets_dir.join("style")))
            .nest_service("/fonts", ServeDir::new(assets_dir.join("fonts")))
            // `/memes` is a Leptos page, so meme images live under `/media/memes`.
            .nest_service("/media/memes", ServeDir::new(assets_dir.join("memes")));
    } else {
        tracing::info!(
            dir = %assets_dir.display(),
            "assets dir not found; serving embedded assets"
        );
        router = router
            .route(
                "/style/{*path}",
                get(|p| embedded::serve_embedded("style", p)),
            )
            .route(
                "/fonts/{*path}",
                get(|p| embedded::serve_embedded("fonts", p)),
            )
            .route(
                "/media/memes/{*path}",
                get(|p| embedded::serve_embedded("memes", p)),
            );
    }

    let pkg_dir =
        Path::new(leptos_options.site_root.as_ref()).join(leptos_options.site_pkg_dir.as_ref());
    if !pkg_dir.is_dir() {
        tracing::info!(
            dir = %pkg_dir.display(),
            "site pkg dir not found; serving embedded WASM bundle"
        );
        router = router.route("/pkg/{*path}", get(|p| embedded::serve_embedded("pkg", p)));
    }

    let router = router
        .leptos_routes_with_context(&state, routes, provide_ctx, {
            let opts = leptos_options.clone();
            move || shell_with_csp(opts.clone())
        })
        .fallback(file_and_error_handler::<AppState, _>(shell_with_csp))
        .with_state(state);

    attach_rate_limit(router, burst)
        .layer(CompressionLayer::new())
        .layer(TraceLayer::new_for_http())
        .layer(middleware::from_fn(add_security_headers))
}

use std::{path::Path, sync::Arc};

use axum::{
    Json, Router,
    extract::{FromRef, State},
    middleware,
    routing::get,
};
use content::ContentBundle;
use leptos::prelude::{LeptosOptions, provide_context};
use leptos_axum::{
    LeptosRoutes, file_and_error_handler, generate_route_list, handle_server_fns_with_context,
};
use serde::Serialize;
use tower_http::{
    compression::CompressionLayer,
    services::{ServeDir, ServeFile},
    trace::TraceLayer,
};
use web_app::{
    App,
    pages::{contribute::DocFetcher, members::UserProfileFetcher, repos::ReposFetcher},
};

use crate::{
    github::RepoService,
    security::{add_security_headers, shell_with_csp},
};

/// Shared application state injected into Axum handlers and Leptos routes.
#[derive(Clone)]
pub struct AppState {
    pub leptos_options: LeptosOptions,
    pub content: Arc<ContentBundle>,
    pub repos: Arc<RepoService>,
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

/// Builds the full Axum router with SSR routes, static assets, `/healthz`, and middleware.
pub fn build_router(state: AppState, assets_dir: &Path) -> Router {
    let routes = generate_route_list(App);
    let leptos_options = state.leptos_options.clone();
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
    let doc_fetcher: DocFetcher = Arc::new(move |kind| {
        let svc = repo_svc.clone();
        Box::pin(async move { svc.get_doc(kind).await })
    });

    let provide_ctx = move || {
        provide_context(members.clone());
        provide_context(memes.clone());
        provide_context(about_html.clone());
        provide_context(repos_fetcher.clone());
        provide_context(profile_fetcher.clone());
        provide_context(doc_fetcher.clone());
    };

    Router::new()
        .route("/healthz", get(healthz))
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
        )
        .nest_service("/style", ServeDir::new(assets_dir.join("style")))
        .nest_service("/fonts", ServeDir::new(assets_dir.join("fonts")))
        // `/memes` is a Leptos page, so meme images live under `/media/memes`.
        .nest_service("/media/memes", ServeDir::new(assets_dir.join("memes")))
        .route_service("/robots.txt", ServeFile::new(assets_dir.join("robots.txt")))
        .leptos_routes_with_context(&state, routes, provide_ctx, {
            let opts = leptos_options.clone();
            move || shell_with_csp(opts.clone())
        })
        .fallback(file_and_error_handler::<AppState, _>(shell_with_csp))
        .with_state(state)
        .layer(CompressionLayer::new())
        .layer(TraceLayer::new_for_http())
        .layer(middleware::from_fn(add_security_headers))
}

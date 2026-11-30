use std::{path::Path, sync::Arc};

use axum::{
    Json, Router,
    extract::{FromRef, State},
    middleware,
    routing::get,
};
use content::ContentBundle;
use leptos::prelude::LeptosOptions;
use leptos_axum::{LeptosRoutes, file_and_error_handler, generate_route_list};
use serde::Serialize;
use tower_http::{
    compression::CompressionLayer,
    services::{ServeDir, ServeFile},
    trace::TraceLayer,
};
use web_app::{App, shell};

use crate::security::add_security_headers;

/// Shared application state injected into Axum handlers and Leptos routes.
#[derive(Clone)]
pub struct AppState {
    pub leptos_options: LeptosOptions,
    pub content: Arc<ContentBundle>,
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
}

async fn healthz(State(state): State<AppState>) -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok",
        service: "hytam-website",
        members_loaded: state.content.members.len(),
        memes_loaded: state.content.memes.len(),
    })
}

/// Builds the full Axum router with SSR routes, static assets, `/healthz`, and middleware.
pub fn build_router(state: AppState, assets_dir: &Path) -> Router {
    let routes = generate_route_list(App);
    let leptos_options = state.leptos_options.clone();

    Router::new()
        .route("/healthz", get(healthz))
        .nest_service("/style", ServeDir::new(assets_dir.join("style")))
        .nest_service("/fonts", ServeDir::new(assets_dir.join("fonts")))
        // `/memes` is a Leptos page, so meme images live under `/media/memes`.
        .nest_service("/media/memes", ServeDir::new(assets_dir.join("memes")))
        .route_service("/robots.txt", ServeFile::new(assets_dir.join("robots.txt")))
        .leptos_routes(&state, routes, {
            let opts = leptos_options.clone();
            move || shell(opts.clone())
        })
        .fallback(file_and_error_handler::<AppState, _>(shell))
        .with_state(state)
        .layer(CompressionLayer::new())
        .layer(TraceLayer::new_for_http())
        .layer(middleware::from_fn(add_security_headers))
}

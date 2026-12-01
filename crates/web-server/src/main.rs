use std::{net::SocketAddr, sync::Arc};

use content::{load_embedded, load_from_dir};
use leptos::prelude::{LeptosOptions, get_configuration};
use tokio::net::TcpListener;
use tracing_subscriber::{EnvFilter, fmt};
use web_server::{
    config::AppConfig,
    github::RepoService,
    routes::{AppState, build_router},
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("web_server=info,tower_http=info"));
    fmt().with_env_filter(filter).init();

    let cfg = AppConfig::from_env()?;
    let bundle = Arc::new(match load_from_dir(&cfg.data_dir) {
        Ok(b) => b,
        Err(err) if !cfg.data_dir.is_dir() => {
            tracing::info!(
                dir = %cfg.data_dir.display(),
                %err,
                "data dir not found; using embedded content"
            );
            load_embedded()?
        }
        Err(err) => return Err(err.into()),
    });
    let allowed_handles = bundle.members.iter().map(|m| m.github.clone()).collect();
    let repos = Arc::new(RepoService::new(
        cfg.github_token,
        cfg.repo_cache_ttl_secs,
        bundle.fallback_repos.clone(),
        allowed_handles,
        bundle.contributing_html.clone(),
        bundle.security_html.clone(),
    ));

    let leptos_options = match get_configuration(None) {
        Ok(conf) if !conf.leptos_options.output_name.trim().is_empty() => conf.leptos_options,
        _ => LeptosOptions::builder()
            .output_name("hytam-website")
            .site_root("target/site")
            .site_pkg_dir("pkg")
            .site_addr(cfg.listen_addr)
            .build(),
    };

    let state = AppState {
        leptos_options,
        content: bundle,
        repos,
        base_url: cfg.base_url,
        rate_limit_burst: cfg.rate_limit_burst,
    };

    let app = build_router(state, &cfg.assets_dir);
    let listener = TcpListener::bind(cfg.listen_addr).await?;
    tracing::info!(addr = %cfg.listen_addr, "hytam-website server listening");

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await?;
    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };

    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut sig) =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            sig.recv().await;
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        () = ctrl_c => {},
        () = terminate => {},
    }
    tracing::info!("shutdown signal received");
}

use std::{env, net::SocketAddr, path::PathBuf};

/// Runtime server configuration loaded from environment variables.
#[derive(Debug, Clone)]
pub struct AppConfig {
    pub listen_addr: SocketAddr,
    pub data_dir: PathBuf,
    pub assets_dir: PathBuf,
    pub github_token: Option<String>,
    pub repo_cache_ttl_secs: u64,
    pub base_url: String,
    pub rate_limit_burst: u32,
}

impl AppConfig {
    /// Builds configuration from `HYTAM_*` and `GITHUB_TOKEN` environment variables.
    pub fn from_env() -> anyhow::Result<Self> {
        let host = env::var("HYTAM_HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
        let port: u16 = env::var("HYTAM_PORT")
            .or_else(|_| env::var("PORT"))
            .unwrap_or_else(|_| "3000".to_string())
            .parse()?;
        let listen_addr: SocketAddr = format!("{host}:{port}").parse()?;
        let data_dir = PathBuf::from(env::var("HYTAM_DATA_DIR").unwrap_or_else(|_| "data".into()));
        let assets_dir =
            PathBuf::from(env::var("HYTAM_ASSETS_DIR").unwrap_or_else(|_| "assets".into()));
        let github_token = env::var("GITHUB_TOKEN")
            .ok()
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty());
        let repo_cache_ttl_secs: u64 = env::var("HYTAM_REPO_CACHE_TTL_SECS")
            .unwrap_or_else(|_| "900".to_string())
            .parse()?;
        let base_url = env::var("HYTAM_BASE_URL")
            .unwrap_or_else(|_| "https://hytam.tech".to_string())
            .trim_end_matches('/')
            .to_string();
        let rate_limit_burst: u32 = env::var("HYTAM_RATE_LIMIT_BURST")
            .unwrap_or_else(|_| "60".to_string())
            .parse()?;

        Ok(Self {
            listen_addr,
            data_dir,
            assets_dir,
            github_token,
            repo_cache_ttl_secs,
            base_url,
            rate_limit_burst,
        })
    }
}

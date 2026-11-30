use std::{env, net::SocketAddr, path::PathBuf};

/// Runtime server configuration loaded from environment variables.
#[derive(Debug, Clone)]
pub struct AppConfig {
    pub listen_addr: SocketAddr,
    pub data_dir: PathBuf,
    pub assets_dir: PathBuf,
}

impl AppConfig {
    /// Builds configuration from `HYTAM_*` environment variables with safe defaults.
    pub fn from_env() -> anyhow::Result<Self> {
        let host = env::var("HYTAM_HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
        let port: u16 = env::var("HYTAM_PORT")
            .unwrap_or_else(|_| "3000".to_string())
            .parse()?;
        let listen_addr: SocketAddr = format!("{host}:{port}").parse()?;
        let data_dir = PathBuf::from(env::var("HYTAM_DATA_DIR").unwrap_or_else(|_| "data".into()));
        let assets_dir =
            PathBuf::from(env::var("HYTAM_ASSETS_DIR").unwrap_or_else(|_| "assets".into()));

        Ok(Self {
            listen_addr,
            data_dir,
            assets_dir,
        })
    }
}

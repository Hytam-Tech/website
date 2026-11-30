use std::{sync::Arc, time::Duration};

use domain::{DataSourceStatus, Repo, ReposPayload};
use jiff::Timestamp;
use moka::future::Cache;
use reqwest::header::{ACCEPT, HeaderMap, USER_AGENT};
use tokio::sync::RwLock;

// Allowlisted GitHub endpoint (anti-SSRF: never accept arbitrary URLs from user input).
const ORG_REPOS_URL: &str = "https://api.github.com/orgs/Hytam-Tech/repos?sort=updated&per_page=50";
const CACHE_KEY: &str = "org_repos";

/// Fetches public Hytam-Tech repositories with TTL caching, rate-limit awareness, and fallback.
#[derive(Clone)]
pub struct RepoService {
    client: reqwest::Client,
    token: Option<String>,
    cache: Cache<&'static str, Vec<Repo>>,
    stale: Arc<RwLock<Option<Vec<Repo>>>>,
    rate_limited_until: Arc<RwLock<Option<Timestamp>>>,
    fallback: Arc<Vec<Repo>>,
    live_enabled: bool,
}

impl RepoService {
    /// Creates a live GitHub-backed service with `moka` TTL caching and local fallback.
    #[must_use]
    pub fn new(token: Option<String>, ttl_secs: u64, fallback: Vec<Repo>) -> Self {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(5))
            .connect_timeout(Duration::from_secs(2))
            .user_agent("hytam-tech-website/0.1")
            .build()
            .unwrap_or_default();

        Self {
            client,
            token,
            cache: Cache::builder()
                .time_to_live(Duration::from_secs(ttl_secs.max(1)))
                .max_capacity(4)
                .build(),
            stale: Arc::new(RwLock::new(None)),
            rate_limited_until: Arc::new(RwLock::new(None)),
            fallback: Arc::new(fallback),
            live_enabled: true,
        }
    }

    /// Deterministic offline service for tests; never performs network calls.
    #[must_use]
    pub fn offline_only(fallback: Vec<Repo>) -> Self {
        Self {
            client: reqwest::Client::new(),
            token: None,
            cache: Cache::builder().max_capacity(4).build(),
            stale: Arc::new(RwLock::new(None)),
            rate_limited_until: Arc::new(RwLock::new(None)),
            fallback: Arc::new(fallback),
            live_enabled: false,
        }
    }

    /// Returns cached, live, stale, or local fallback repositories.
    pub async fn get_repos(&self) -> ReposPayload {
        if let Some(repos) = self.cache.get(CACHE_KEY).await {
            return ReposPayload {
                repos,
                source: DataSourceStatus::Cached,
            };
        }

        if !self.live_enabled || self.is_rate_limited().await {
            return self.fallback_or_stale().await;
        }

        match self.fetch_from_github().await {
            Some(repos) => {
                self.cache.insert(CACHE_KEY, repos.clone()).await;
                *self.stale.write().await = Some(repos.clone());
                ReposPayload {
                    repos,
                    source: DataSourceStatus::Live,
                }
            }
            None => self.fallback_or_stale().await,
        }
    }

    /// Reports whether fresh repository data is currently cached.
    pub async fn is_cached(&self) -> bool {
        self.cache.contains_key(CACHE_KEY)
    }

    async fn is_rate_limited(&self) -> bool {
        let guard = self.rate_limited_until.read().await;
        match *guard {
            Some(until) => Timestamp::now() < until,
            None => false,
        }
    }

    async fn fallback_or_stale(&self) -> ReposPayload {
        if let Some(stale) = self.stale.read().await.clone() {
            return ReposPayload {
                repos: stale,
                source: DataSourceStatus::StaleCache,
            };
        }
        ReposPayload {
            repos: (*self.fallback).clone(),
            source: DataSourceStatus::LocalFallback,
        }
    }

    async fn fetch_from_github(&self) -> Option<Vec<Repo>> {
        let mut req = self
            .client
            .get(ORG_REPOS_URL)
            .header(ACCEPT, "application/vnd.github+json")
            .header(USER_AGENT, "hytam-tech-website/0.1");

        if let Some(token) = &self.token {
            req = req.bearer_auth(token);
        }

        let resp = match req.send().await {
            Ok(resp) => resp,
            Err(err) => {
                tracing::warn!(error = %err, "github repos request failed; using fallback");
                return None;
            }
        };

        let status = resp.status();
        let headers = resp.headers().clone();

        if status.as_u16() == 403 || status.as_u16() == 429 || is_quota_exhausted(&headers) {
            let until = parse_rate_limit_reset(&headers)
                .unwrap_or_else(|| Timestamp::now() + jiff::SignedDuration::from_secs(60));
            *self.rate_limited_until.write().await = Some(until);
            tracing::warn!(%status, %until, "github rate limit hit; using fallback");
            return None;
        }

        if !status.is_success() {
            tracing::warn!(%status, "github repos returned non-success status; using fallback");
            return None;
        }

        match resp.json::<Vec<Repo>>().await {
            Ok(repos) => Some(repos),
            Err(err) => {
                tracing::warn!(error = %err, "failed to parse github repos json; using fallback");
                None
            }
        }
    }
}

fn is_quota_exhausted(headers: &HeaderMap) -> bool {
    headers
        .get("x-ratelimit-remaining")
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.trim() == "0")
}

fn parse_rate_limit_reset(headers: &HeaderMap) -> Option<Timestamp> {
    let secs: i64 = headers
        .get("x-ratelimit-reset")?
        .to_str()
        .ok()?
        .trim()
        .parse()
        .ok()?;
    Timestamp::from_second(secs).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_fallback() -> Vec<Repo> {
        vec![Repo {
            name: "website".to_string(),
            description: Some("Hytam site".to_string()),
            html_url: "https://github.com/Hytam-Tech/website".to_string(),
            language: Some("Rust".to_string()),
            stargazers_count: 1,
            updated_at: Some("2026-11-30T00:00:00Z".to_string()),
        }]
    }

    #[tokio::test]
    async fn offline_only_returns_local_fallback() {
        let svc = RepoService::offline_only(sample_fallback());
        let payload = svc.get_repos().await;
        assert_eq!(payload.source, DataSourceStatus::LocalFallback);
        assert_eq!(payload.repos.len(), 1);
        assert_eq!(payload.repos[0].name, "website");
    }

    #[tokio::test]
    async fn cache_hit_returns_cached_status() {
        let svc = RepoService::offline_only(sample_fallback());
        svc.cache.insert(CACHE_KEY, sample_fallback()).await;
        assert!(svc.is_cached().await);
        let payload = svc.get_repos().await;
        assert_eq!(payload.source, DataSourceStatus::Cached);
    }

    #[tokio::test]
    async fn rate_limited_returns_stale_when_available() {
        let svc = RepoService::offline_only(sample_fallback());
        let stale_repo = Repo {
            name: ".github".to_string(),
            description: None,
            html_url: "https://github.com/Hytam-Tech/.github".to_string(),
            language: None,
            stargazers_count: 0,
            updated_at: None,
        };
        *svc.stale.write().await = Some(vec![stale_repo]);
        *svc.rate_limited_until.write().await =
            Some(Timestamp::now() + jiff::SignedDuration::from_secs(60));

        let payload = svc.get_repos().await;
        assert_eq!(payload.source, DataSourceStatus::StaleCache);
        assert_eq!(payload.repos[0].name, ".github");
    }

    #[test]
    fn parses_github_repos_json() {
        let raw = r#"[{"name":"website","description":"Rust On TOP!","html_url":"https://github.com/Hytam-Tech/website","language":"Rust","stargazers_count":5,"updated_at":"2026-11-30T10:00:00Z"}]"#;
        let repos: Vec<Repo> = serde_json::from_str(raw).expect("valid github json");
        assert_eq!(repos.len(), 1);
        assert_eq!(repos[0].stargazers_count, 5);
    }
}

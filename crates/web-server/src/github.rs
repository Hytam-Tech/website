use std::{collections::HashSet, sync::Arc, time::Duration};

use content::render_markdown_safe;
use domain::{
    DataSourceStatus, DocKind, DocPayload, GitHubUserProfile, Meme, MemesPayload, Repo,
    ReposPayload,
};
use jiff::Timestamp;
use moka::future::Cache;
use reqwest::header::{ACCEPT, HeaderMap, USER_AGENT};
use serde::Deserialize;
use tokio::sync::RwLock;

// Allowlisted GitHub endpoints (anti-SSRF: never accept arbitrary URLs or unvalidated handles).
const ORG_REPOS_URL: &str = "https://api.github.com/orgs/Hytam-Tech/repos?sort=updated&per_page=50";
const RAW_CONTRIBUTING_URL: &str =
    "https://raw.githubusercontent.com/Hytam-Tech/.github/main/CONTRIBUTING.md";
const RAW_SECURITY_URL: &str =
    "https://raw.githubusercontent.com/Hytam-Tech/.github/main/SECURITY.md";
const LIVE_MEME_API_URL: &str = "https://meme-api.com/gimme/ProgrammerHumor/8";
const CACHE_KEY: &str = "org_repos";
const MEME_CACHE_KEY: &str = "live_memes";
const PROFILE_TTL_SECS: u64 = 3600;
const DOC_TTL_SECS: u64 = 3600;
const MEME_TTL_SECS: u64 = 900;

#[derive(Debug, Deserialize)]
struct MemeApiResponse {
    #[serde(default)]
    memes: Vec<MemeApiItem>,
}

#[derive(Debug, Deserialize)]
struct MemeApiItem {
    title: String,
    url: String,
    #[serde(default)]
    nsfw: bool,
    #[serde(default)]
    subreddit: String,
    #[serde(default, rename = "postLink")]
    post_link: String,
}

#[derive(Debug, Deserialize)]
struct GitHubUserApi {
    login: String,
    #[serde(default)]
    bio: Option<String>,
    #[serde(default)]
    location: Option<String>,
    #[serde(default)]
    company: Option<String>,
    #[serde(default)]
    public_repos: u32,
    #[serde(default)]
    followers: u32,
    #[serde(default)]
    following: u32,
    #[serde(default)]
    created_at: Option<String>,
}

/// Fetches public Hytam-Tech repositories and allowlisted member profiles with TTL cache + fallback.
#[derive(Clone)]
pub struct RepoService {
    client: reqwest::Client,
    token: Option<String>,
    cache: Cache<&'static str, Vec<Repo>>,
    profile_cache: Cache<String, GitHubUserProfile>,
    doc_cache: Cache<DocKind, String>,
    meme_cache: Cache<&'static str, Vec<Meme>>,
    stale: Arc<RwLock<Option<Vec<Repo>>>>,
    rate_limited_until: Arc<RwLock<Option<Timestamp>>>,
    fallback: Arc<Vec<Repo>>,
    fallback_contributing_html: Arc<String>,
    fallback_security_html: Arc<String>,
    allowed_handles: Arc<HashSet<String>>,
    live_enabled: bool,
}

impl RepoService {
    /// Creates a live GitHub-backed service with `moka` TTL caching and local fallback.
    #[must_use]
    pub fn new(
        token: Option<String>,
        ttl_secs: u64,
        fallback: Vec<Repo>,
        allowed_handles: Vec<String>,
        fallback_contributing_html: String,
        fallback_security_html: String,
    ) -> Self {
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
            profile_cache: Cache::builder()
                .time_to_live(Duration::from_secs(PROFILE_TTL_SECS))
                .max_capacity(32)
                .build(),
            doc_cache: Cache::builder()
                .time_to_live(Duration::from_secs(DOC_TTL_SECS))
                .max_capacity(4)
                .build(),
            meme_cache: Cache::builder()
                .time_to_live(Duration::from_secs(MEME_TTL_SECS))
                .max_capacity(4)
                .build(),
            stale: Arc::new(RwLock::new(None)),
            rate_limited_until: Arc::new(RwLock::new(None)),
            fallback: Arc::new(fallback),
            fallback_contributing_html: Arc::new(fallback_contributing_html),
            fallback_security_html: Arc::new(fallback_security_html),
            allowed_handles: Arc::new(
                allowed_handles
                    .into_iter()
                    .map(|h| h.to_ascii_lowercase())
                    .collect(),
            ),
            live_enabled: true,
        }
    }

    /// Deterministic offline service for tests; never performs network calls.
    #[must_use]
    pub fn offline_only(
        fallback: Vec<Repo>,
        allowed_handles: Vec<String>,
        fallback_contributing_html: String,
        fallback_security_html: String,
    ) -> Self {
        Self {
            client: reqwest::Client::new(),
            token: None,
            cache: Cache::builder().max_capacity(4).build(),
            profile_cache: Cache::builder().max_capacity(32).build(),
            doc_cache: Cache::builder().max_capacity(4).build(),
            meme_cache: Cache::builder().max_capacity(4).build(),
            stale: Arc::new(RwLock::new(None)),
            rate_limited_until: Arc::new(RwLock::new(None)),
            fallback: Arc::new(fallback),
            fallback_contributing_html: Arc::new(fallback_contributing_html),
            fallback_security_html: Arc::new(fallback_security_html),
            allowed_handles: Arc::new(
                allowed_handles
                    .into_iter()
                    .map(|h| h.to_ascii_lowercase())
                    .collect(),
            ),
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

        match self.fetch_json::<Vec<Repo>>(ORG_REPOS_URL).await {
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

    /// Fetches a public GitHub profile + top 3 repos for an allowlisted Hytam-Tech member.
    pub async fn get_user_profile(&self, handle: &str) -> Option<GitHubUserProfile> {
        let key = handle.trim().to_ascii_lowercase();
        if !self.allowed_handles.contains(&key) {
            return None;
        }

        if let Some(mut cached) = self.profile_cache.get(&key).await {
            cached.source = DataSourceStatus::Cached;
            return Some(cached);
        }

        if !self.live_enabled || self.is_rate_limited().await {
            return Some(fallback_profile(handle.trim()));
        }

        let user_url = format!("https://api.github.com/users/{key}");
        let repos_url = format!("https://api.github.com/users/{key}/repos?sort=pushed&per_page=3");
        let (user_res, repos_res) = tokio::join!(
            self.fetch_json::<GitHubUserApi>(&user_url),
            self.fetch_json::<Vec<Repo>>(&repos_url)
        );

        let Some(user) = user_res else {
            return Some(fallback_profile(handle.trim()));
        };

        let profile = GitHubUserProfile {
            login: user.login,
            bio: user.bio,
            location: user.location,
            company: user.company,
            public_repos: user.public_repos,
            followers: user.followers,
            following: user.following,
            created_at: user.created_at,
            top_repos: repos_res.unwrap_or_default(),
            source: DataSourceStatus::Live,
        };
        self.profile_cache.insert(key, profile.clone()).await;
        Some(profile)
    }

    /// Fetches and sanitizes `CONTRIBUTING.md` or `SECURITY.md` from `Hytam-Tech/.github`.
    pub async fn get_doc(&self, kind: DocKind) -> DocPayload {
        if let Some(html) = self.doc_cache.get(&kind).await {
            return DocPayload {
                html,
                source: DataSourceStatus::Cached,
            };
        }

        let fallback_html = match kind {
            DocKind::Contributing => &self.fallback_contributing_html,
            DocKind::Security => &self.fallback_security_html,
        };

        if !self.live_enabled || self.is_rate_limited().await {
            return DocPayload {
                html: (**fallback_html).clone(),
                source: DataSourceStatus::LocalFallback,
            };
        }

        let url = match kind {
            DocKind::Contributing => RAW_CONTRIBUTING_URL,
            DocKind::Security => RAW_SECURITY_URL,
        };

        match self.fetch_text(url).await {
            Some(raw_md) => {
                let sanitized = render_markdown_safe(&raw_md);
                self.doc_cache.insert(kind, sanitized.clone()).await;
                DocPayload {
                    html: sanitized,
                    source: DataSourceStatus::Live,
                }
            }
            None => DocPayload {
                html: (**fallback_html).clone(),
                source: DataSourceStatus::LocalFallback,
            },
        }
    }

    async fn fetch_text(&self, url: &str) -> Option<String> {
        let mut req = self
            .client
            .get(url)
            .header(USER_AGENT, "hytam-tech-website/0.1");
        if let Some(token) = &self.token {
            req = req.bearer_auth(token);
        }
        let resp = match req.send().await {
            Ok(r) if r.status().is_success() => r,
            Ok(r) => {
                tracing::warn!(status = %r.status(), %url, "raw doc fetch returned non-success");
                return None;
            }
            Err(err) => {
                tracing::warn!(error = %err, %url, "raw doc fetch failed; using fallback");
                return None;
            }
        };
        resp.text().await.ok()
    }

    /// Reports whether fresh repository data is currently cached.
    pub async fn is_cached(&self) -> bool {
        self.cache.contains_key(CACHE_KEY)
    }

    /// Fetches live SFW programmer memes (cached 15 min) prepended to local memes, with local fallback.
    pub async fn get_memes(&self, local_memes: &[Meme]) -> MemesPayload {
        if let Some(cached) = self.meme_cache.get(MEME_CACHE_KEY).await {
            return MemesPayload {
                memes: combine_memes(cached, local_memes),
                source: DataSourceStatus::Cached,
            };
        }

        if !self.live_enabled {
            return MemesPayload {
                memes: local_memes.to_vec(),
                source: DataSourceStatus::LocalFallback,
            };
        }

        let resp = match self
            .client
            .get(LIVE_MEME_API_URL)
            .header(USER_AGENT, "hytam-tech-website/0.1")
            .send()
            .await
        {
            Ok(r) if r.status().is_success() => r,
            Ok(r) => {
                tracing::warn!(status = %r.status(), "live meme api returned non-success");
                return MemesPayload {
                    memes: local_memes.to_vec(),
                    source: DataSourceStatus::LocalFallback,
                };
            }
            Err(err) => {
                tracing::warn!(error = %err, "live meme api request failed; using fallback");
                return MemesPayload {
                    memes: local_memes.to_vec(),
                    source: DataSourceStatus::LocalFallback,
                };
            }
        };

        let parsed = match resp.json::<MemeApiResponse>().await {
            Ok(p) => p,
            Err(err) => {
                tracing::warn!(error = %err, "failed to parse live meme json; using fallback");
                return MemesPayload {
                    memes: local_memes.to_vec(),
                    source: DataSourceStatus::LocalFallback,
                };
            }
        };

        let live = map_live_memes(parsed.memes);
        if live.is_empty() {
            tracing::warn!("live meme api returned no safe i.redd.it entries; using fallback");
            return MemesPayload {
                memes: local_memes.to_vec(),
                source: DataSourceStatus::LocalFallback,
            };
        }

        self.meme_cache.insert(MEME_CACHE_KEY, live.clone()).await;
        MemesPayload {
            memes: combine_memes(live, local_memes),
            source: DataSourceStatus::Live,
        }
    }

    /// Invalidates the live meme cache and fetches a fresh batch.
    pub async fn refresh_memes(&self, local_memes: &[Meme]) -> MemesPayload {
        self.meme_cache.invalidate(MEME_CACHE_KEY).await;
        self.get_memes(local_memes).await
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

    async fn fetch_json<T: for<'de> Deserialize<'de>>(&self, url: &str) -> Option<T> {
        let mut req = self
            .client
            .get(url)
            .header(ACCEPT, "application/vnd.github+json")
            .header(USER_AGENT, "hytam-tech-website/0.1");

        if let Some(token) = &self.token {
            req = req.bearer_auth(token);
        }

        let resp = match req.send().await {
            Ok(resp) => resp,
            Err(err) => {
                tracing::warn!(error = %err, %url, "github request failed; using fallback");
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
            tracing::warn!(%status, %url, "github returned non-success status; using fallback");
            return None;
        }

        match resp.json::<T>().await {
            Ok(parsed) => Some(parsed),
            Err(err) => {
                tracing::warn!(error = %err, %url, "failed to parse github json; using fallback");
                None
            }
        }
    }
}

fn fallback_profile(handle: &str) -> GitHubUserProfile {
    GitHubUserProfile {
        login: handle.to_string(),
        bio: None,
        location: None,
        company: Some("Hytam-Tech".to_string()),
        public_repos: 0,
        followers: 0,
        following: 0,
        created_at: None,
        top_repos: Vec::new(),
        source: DataSourceStatus::LocalFallback,
    }
}

fn map_live_memes(items: Vec<MemeApiItem>) -> Vec<Meme> {
    items
        .into_iter()
        .filter(|item| !item.nsfw && item.url.starts_with("https://i.redd.it/"))
        .enumerate()
        .map(|(idx, item)| {
            let body = if item.post_link.is_empty() {
                format!("r/{}", item.subreddit)
            } else {
                format!("r/{} · {}", item.subreddit, item.post_link)
            };
            Meme {
                id: format!("live-{idx}"),
                category: "live-feed".to_string(),
                title: item.title,
                body,
                ascii: None,
                image_path: Some(item.url),
            }
        })
        .collect()
}

fn combine_memes(mut live: Vec<Meme>, local: &[Meme]) -> Vec<Meme> {
    live.extend(local.iter().cloned());
    live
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

    fn sample_handles() -> Vec<String> {
        vec!["luciaans".to_string(), "aw4e".to_string()]
    }

    fn offline_svc() -> RepoService {
        RepoService::offline_only(
            sample_fallback(),
            sample_handles(),
            "<h1>Contributing</h1>".to_string(),
            "<h1>Security Policy</h1>".to_string(),
        )
    }

    #[tokio::test]
    async fn offline_only_returns_local_fallback() {
        let svc = offline_svc();
        let payload = svc.get_repos().await;
        assert_eq!(payload.source, DataSourceStatus::LocalFallback);
        assert_eq!(payload.repos.len(), 1);
        assert_eq!(payload.repos[0].name, "website");
    }

    #[tokio::test]
    async fn cache_hit_returns_cached_status() {
        let svc = offline_svc();
        svc.cache.insert(CACHE_KEY, sample_fallback()).await;
        assert!(svc.is_cached().await);
        let payload = svc.get_repos().await;
        assert_eq!(payload.source, DataSourceStatus::Cached);
    }

    #[tokio::test]
    async fn rate_limited_returns_stale_when_available() {
        let svc = offline_svc();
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

    #[tokio::test]
    async fn rejects_unknown_handle_anti_ssrf() {
        let svc = offline_svc();
        assert!(svc.get_user_profile("../evil").await.is_none());
        assert!(svc.get_user_profile("not-an-owner").await.is_none());

        let allowed = svc
            .get_user_profile("LUCIAANS")
            .await
            .expect("allowlisted handle returns fallback");
        assert_eq!(allowed.source, DataSourceStatus::LocalFallback);
        assert_eq!(allowed.login, "LUCIAANS");
    }

    #[tokio::test]
    async fn offline_doc_returns_local_fallback() {
        let svc = offline_svc();
        let contrib = svc.get_doc(DocKind::Contributing).await;
        assert_eq!(contrib.source, DataSourceStatus::LocalFallback);
        assert!(contrib.html.contains("Contributing"));

        let sec = svc.get_doc(DocKind::Security).await;
        assert_eq!(sec.source, DataSourceStatus::LocalFallback);
        assert!(sec.html.contains("Security Policy"));
    }

    #[test]
    fn parses_github_repos_json() {
        let raw = r#"[{"name":"website","description":"Rust On TOP!","html_url":"https://github.com/Hytam-Tech/website","language":"Rust","stargazers_count":5,"updated_at":"2026-11-30T10:00:00Z"}]"#;
        let repos: Vec<Repo> = serde_json::from_str(raw).expect("valid github json");
        assert_eq!(repos.len(), 1);
        assert_eq!(repos[0].stargazers_count, 5);
    }

    #[tokio::test]
    async fn offline_memes_returns_local_fallback() {
        let svc = offline_svc();
        let local = vec![Meme {
            id: "local-1".to_string(),
            category: "borrow-checker".to_string(),
            title: "Nego".to_string(),
            body: "Pinjam sebentar".to_string(),
            ascii: None,
            image_path: None,
        }];
        let payload = svc.get_memes(&local).await;
        assert_eq!(payload.source, DataSourceStatus::LocalFallback);
        assert_eq!(payload.memes.len(), 1);
        assert_eq!(payload.memes[0].id, "local-1");
    }

    #[test]
    fn map_live_memes_filters_nsfw_and_non_redd_it_urls() {
        let items = vec![
            MemeApiItem {
                title: "Safe Rust meme".to_string(),
                url: "https://i.redd.it/abc123.png".to_string(),
                nsfw: false,
                subreddit: "ProgrammerHumor".to_string(),
                post_link: "https://redd.it/xyz".to_string(),
            },
            MemeApiItem {
                title: "NSFW".to_string(),
                url: "https://i.redd.it/nsfw.png".to_string(),
                nsfw: true,
                subreddit: "ProgrammerHumor".to_string(),
                post_link: String::new(),
            },
            MemeApiItem {
                title: "Untrusted host".to_string(),
                url: "https://evil.example/meme.png".to_string(),
                nsfw: false,
                subreddit: "ProgrammerHumor".to_string(),
                post_link: String::new(),
            },
        ];
        let mapped = map_live_memes(items);
        assert_eq!(mapped.len(), 1);
        assert_eq!(mapped[0].category, "live-feed");
        assert_eq!(
            mapped[0].image_path.as_deref(),
            Some("https://i.redd.it/abc123.png")
        );
    }
}

use serde::{Deserialize, Serialize};

/// Supported terminal color themes backed by CSS variables.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ThemeId {
    #[default]
    Hytam,
    TokyoNight,
    Gruvbox,
    Catppuccin,
    Dracula,
    Solarized,
}

impl ThemeId {
    /// Ordered list of all available themes.
    pub const ALL: [Self; 6] = [
        Self::Hytam,
        Self::TokyoNight,
        Self::Gruvbox,
        Self::Catppuccin,
        Self::Dracula,
        Self::Solarized,
    ];

    /// Canonical theme identifier used in cookies, commands, and URLs.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Hytam => "hytam",
            Self::TokyoNight => "tokyo-night",
            Self::Gruvbox => "gruvbox",
            Self::Catppuccin => "catppuccin",
            Self::Dracula => "dracula",
            Self::Solarized => "solarized",
        }
    }

    /// CSS class attached to the root HTML element.
    #[must_use]
    pub const fn css_class(self) -> &'static str {
        match self {
            Self::Hytam => "theme-hytam",
            Self::TokyoNight => "theme-tokyo-night",
            Self::Gruvbox => "theme-gruvbox",
            Self::Catppuccin => "theme-catppuccin",
            Self::Dracula => "theme-dracula",
            Self::Solarized => "theme-solarized",
        }
    }

    /// Parses a user-provided theme name case-insensitively.
    #[must_use]
    pub fn from_name(input: &str) -> Option<Self> {
        match input.trim().to_ascii_lowercase().as_str() {
            "hytam" | "dark" | "black" | "oled" => Some(Self::Hytam),
            "tokyo-night" | "tokyonight" => Some(Self::TokyoNight),
            "gruvbox" => Some(Self::Gruvbox),
            "catppuccin" => Some(Self::Catppuccin),
            "dracula" => Some(Self::Dracula),
            "solarized" => Some(Self::Solarized),
            _ => None,
        }
    }
}

/// Parses `hytam_theme=<name>` from an HTTP `Cookie` header, defaulting to [`ThemeId::Hytam`].
#[must_use]
pub fn parse_theme_cookie(cookie_header: &str) -> ThemeId {
    for part in cookie_header.split(';') {
        let trimmed = part.trim();
        if let Some(val) = trimmed.strip_prefix("hytam_theme=")
            && let Some(theme) = ThemeId::from_name(val)
        {
            return theme;
        }
    }
    ThemeId::default()
}

/// Top-level tmux windows mapped to real SSR routes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum WindowId {
    #[default]
    Home,
    Members,
    Repos,
    About,
    Memes,
    Contribute,
}

impl WindowId {
    /// Ordered list of primary tmux windows shown in the status bar.
    pub const ALL: [Self; 6] = [
        Self::Home,
        Self::Members,
        Self::Repos,
        Self::About,
        Self::Memes,
        Self::Contribute,
    ];

    /// Numeric tmux window index (`0`..`5`).
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::Home => 0,
            Self::Members => 1,
            Self::Repos => 2,
            Self::About => 3,
            Self::Memes => 4,
            Self::Contribute => 5,
        }
    }

    /// Short tmux status bar label (`0:home`, etc.).
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Home => "0:home",
            Self::Members => "1:members",
            Self::Repos => "2:repos",
            Self::About => "3:about",
            Self::Memes => "4:gallery",
            Self::Contribute => "5:contribute",
        }
    }

    /// Canonical HTTP route path for SSR navigation.
    #[must_use]
    pub const fn route(self) -> &'static str {
        match self {
            Self::Home => "/",
            Self::Members => "/members",
            Self::Repos => "/repos",
            Self::About => "/about",
            Self::Memes => "/gallery",
            Self::Contribute => "/contribute",
        }
    }

    /// Resolves a route path into its owning tmux window.
    #[must_use]
    pub fn from_route(path: &str) -> Self {
        let trimmed = path.trim_matches('/');
        let first = trimmed.split('/').next().unwrap_or("");
        match first {
            "members" => Self::Members,
            "repos" => Self::Repos,
            "about" => Self::About,
            "gallery" | "memes" => Self::Memes,
            "contribute" | "security" => Self::Contribute,
            _ => Self::Home,
        }
    }
}

/// External and social links for an organization member.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct MemberLinks {
    pub github: String,
    #[serde(default)]
    pub website: Option<String>,
    #[serde(default)]
    pub x: Option<String>,
    #[serde(default)]
    pub linkedin: Option<String>,
}

/// Static organization owner profile loaded from `data/members.toml`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Member {
    pub display_name: String,
    pub github: String,
    pub role: String,
    pub bio_one_liner_meme: String,
    #[serde(default)]
    pub stack: Vec<String>,
    pub status_joke: String,
    #[serde(default)]
    pub cpu_pct: f32,
    #[serde(default)]
    pub mem_pct: f32,
    pub links: MemberLinks,
}

/// Public organization repository metadata (live GitHub API or local fallback).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Repo {
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    pub html_url: String,
    #[serde(default)]
    pub language: Option<String>,
    #[serde(default)]
    pub stargazers_count: u32,
    #[serde(default)]
    pub updated_at: Option<String>,
}

/// Terminal meme feed entry loaded from `data/memes.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Meme {
    pub id: String,
    pub category: String,
    pub title: String,
    pub body: String,
    #[serde(default)]
    pub ascii: Option<String>,
    #[serde(default)]
    pub image_path: Option<String>,
}

/// Freshness indicator for externally fetched data.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DataSourceStatus {
    Live,
    Cached,
    StaleCache,
    LocalFallback,
}

impl DataSourceStatus {
    /// Short badge label shown in UI headers.
    #[must_use]
    pub const fn badge(self) -> &'static str {
        match self {
            Self::Live => "live",
            Self::Cached => "cached",
            Self::StaleCache => "stale-cache",
            Self::LocalFallback => "offline-fallback",
        }
    }
}

/// Repository list paired with its cache/fallback status.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReposPayload {
    pub repos: Vec<Repo>,
    pub source: DataSourceStatus,
}

/// Meme list paired with its cache/fallback status.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MemesPayload {
    pub memes: Vec<Meme>,
    pub source: DataSourceStatus,
}

/// Public GitHub user profile + top repositories for the `1:members` detail pane.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GitHubUserProfile {
    pub login: String,
    #[serde(default)]
    pub bio: Option<String>,
    #[serde(default)]
    pub location: Option<String>,
    #[serde(default)]
    pub company: Option<String>,
    pub public_repos: u32,
    pub followers: u32,
    pub following: u32,
    #[serde(default)]
    pub created_at: Option<String>,
    #[serde(default)]
    pub top_repos: Vec<Repo>,
    pub source: DataSourceStatus,
}

/// Community markdown document fetched from `Hytam-Tech/.github` or local fallback.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DocKind {
    Contributing,
    Security,
}

/// Sanitized HTML document paired with its cache/fallback status.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DocPayload {
    pub html: String,
    pub source: DataSourceStatus,
}

/// Extracts `YYYY-MM-DD` from an ISO-8601 timestamp string, returning `"-"` if unavailable.
#[must_use]
pub fn format_iso_date(iso: Option<&str>) -> &str {
    match iso.and_then(|s| s.get(..10)) {
        Some(date) => date,
        None => "-",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_round_trip() {
        for theme in ThemeId::ALL {
            assert_eq!(ThemeId::from_name(theme.as_str()), Some(theme));
            assert!(theme.css_class().starts_with("theme-"));
        }
        assert_eq!(ThemeId::from_name("DRACULA"), Some(ThemeId::Dracula));
        assert_eq!(ThemeId::from_name("unknown"), None);
    }

    #[test]
    fn window_route_round_trip() {
        for (idx, win) in WindowId::ALL.iter().enumerate() {
            assert_eq!(win.index(), idx);
            assert_eq!(WindowId::from_route(win.route()), *win);
        }
        assert_eq!(WindowId::from_route("/security"), WindowId::Contribute);
        assert_eq!(WindowId::from_route("/members/luciaans"), WindowId::Members);
    }

    #[test]
    fn iso_date_and_source_badge() {
        assert_eq!(format_iso_date(Some("2026-11-30T12:34:56Z")), "2026-11-30");
        assert_eq!(format_iso_date(Some("short")), "-");
        assert_eq!(format_iso_date(None), "-");
        assert_eq!(DataSourceStatus::Live.badge(), "live");
        assert_eq!(DataSourceStatus::LocalFallback.badge(), "offline-fallback");
    }

    #[test]
    fn parses_theme_cookie() {
        assert_eq!(
            parse_theme_cookie("foo=bar; hytam_theme=gruvbox; other=1"),
            ThemeId::Gruvbox
        );
        assert_eq!(parse_theme_cookie("hytam_theme=invalid"), ThemeId::Hytam);
        assert_eq!(parse_theme_cookie(""), ThemeId::Hytam);
    }
}

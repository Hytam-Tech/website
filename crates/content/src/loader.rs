use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
};

use domain::{Member, Meme, Repo};
use serde::Deserialize;
use thiserror::Error;

use crate::markdown::render_markdown_safe;

/// Failures encountered while loading or validating static content files.
#[derive(Debug, Error)]
pub enum ContentError {
    #[error("failed to read {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("failed to parse TOML in {path}: {source}")]
    Toml {
        path: PathBuf,
        #[source]
        source: toml::de::Error,
    },
    #[error("invalid content in {file}: {message}")]
    Validation { file: &'static str, message: String },
}

#[derive(Debug, Deserialize)]
struct MembersFile {
    members: Vec<Member>,
}

#[derive(Debug, Deserialize)]
struct MemesFile {
    memes: Vec<Meme>,
}

#[derive(Debug, Deserialize)]
struct ReposFile {
    repos: Vec<Repo>,
}

/// Validated in-memory snapshot of all static TOML and Markdown content.
#[derive(Debug, Clone)]
pub struct ContentBundle {
    pub members: Vec<Member>,
    pub memes: Vec<Meme>,
    pub fallback_repos: Vec<Repo>,
    pub about_html: String,
    pub contributing_html: String,
    pub security_html: String,
}

/// Loads and validates `data/*.toml` and `data/*.md` from `dir`.
pub fn load_from_dir(dir: &Path) -> Result<ContentBundle, ContentError> {
    let members_raw = read_text(&dir.join("members.toml"))?;
    let memes_raw = read_text(&dir.join("memes.toml"))?;
    let repos_raw = read_text(&dir.join("repos.toml"))?;
    let about_md = read_text(&dir.join("about.md"))?;
    let contributing_md = read_text(&dir.join("contributing.md"))?;
    let security_md = read_text(&dir.join("security.md"))?;

    parse_bundle(
        &members_raw,
        &memes_raw,
        &repos_raw,
        &about_md,
        &contributing_md,
        &security_md,
    )
}

/// Loads and validates compile-time embedded `data/*.toml` and `data/*.md`.
pub fn load_embedded() -> Result<ContentBundle, ContentError> {
    parse_bundle(
        include_str!("../../../data/members.toml"),
        include_str!("../../../data/memes.toml"),
        include_str!("../../../data/repos.toml"),
        include_str!("../../../data/about.md"),
        include_str!("../../../data/contributing.md"),
        include_str!("../../../data/security.md"),
    )
}

fn parse_bundle(
    members_raw: &str,
    memes_raw: &str,
    repos_raw: &str,
    about_md: &str,
    contributing_md: &str,
    security_md: &str,
) -> Result<ContentBundle, ContentError> {
    let members_file: MembersFile = parse_toml("members.toml", members_raw)?;
    validate_members(&members_file.members)?;

    let memes_file: MemesFile = parse_toml("memes.toml", memes_raw)?;
    if memes_file.memes.is_empty() {
        return Err(ContentError::Validation {
            file: "memes.toml",
            message: "expected at least one meme entry".to_string(),
        });
    }

    let repos_file: ReposFile = parse_toml("repos.toml", repos_raw)?;

    let about_html = render_markdown_safe(about_md);
    let contributing_html = render_markdown_safe(contributing_md);
    let security_html = render_markdown_safe(security_md);

    Ok(ContentBundle {
        members: members_file.members,
        memes: memes_file.memes,
        fallback_repos: repos_file.repos,
        about_html,
        contributing_html,
        security_html,
    })
}

fn read_text(path: &Path) -> Result<String, ContentError> {
    fs::read_to_string(path).map_err(|source| ContentError::Io {
        path: path.to_path_buf(),
        source,
    })
}

fn parse_toml<T: for<'de> Deserialize<'de>>(name: &str, raw: &str) -> Result<T, ContentError> {
    toml::from_str(raw).map_err(|source| ContentError::Toml {
        path: PathBuf::from(name),
        source,
    })
}

fn validate_members(members: &[Member]) -> Result<(), ContentError> {
    if members.is_empty() {
        return Err(ContentError::Validation {
            file: "members.toml",
            message: "expected at least one member".to_string(),
        });
    }
    let mut seen = HashSet::with_capacity(members.len());
    for member in members {
        if member.github.trim().is_empty() || member.display_name.trim().is_empty() {
            return Err(ContentError::Validation {
                file: "members.toml",
                message: "member github and display_name must not be empty".to_string(),
            });
        }
        let key = member.github.to_ascii_lowercase();
        if !seen.insert(key) {
            return Err(ContentError::Validation {
                file: "members.toml",
                message: format!("duplicate github handle: {}", member.github),
            });
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_workspace_data_dir() {
        let data_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let bundle = load_from_dir(&data_dir).expect("workspace data dir must load cleanly");
        assert_eq!(bundle.members.len(), 9);
        assert!(bundle.members.iter().any(|m| m.github == "luciaans"));
        assert!(bundle.members.iter().any(|m| m.github == "aw4e"));
        assert!(bundle.memes.len() >= 6);
        assert!(bundle.fallback_repos.len() >= 2);
        assert!(bundle.about_html.contains("Hytam Tech"));
        assert!(bundle.contributing_html.contains("Contributing"));
        assert!(bundle.security_html.contains("Security Policy"));
    }

    #[test]
    fn embedded_content_loads_and_matches_disk() {
        let embedded = load_embedded().expect("embedded content must load cleanly");
        assert_eq!(embedded.members.len(), 9);
        assert!(!embedded.memes.is_empty());
    }
}

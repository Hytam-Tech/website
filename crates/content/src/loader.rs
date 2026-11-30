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
    let members_file: MembersFile = read_toml(&dir.join("members.toml"))?;
    validate_members(&members_file.members)?;

    let memes_file: MemesFile = read_toml(&dir.join("memes.toml"))?;
    if memes_file.memes.is_empty() {
        return Err(ContentError::Validation {
            file: "memes.toml",
            message: "expected at least one meme entry".to_string(),
        });
    }

    let repos_file: ReposFile = read_toml(&dir.join("repos.toml"))?;

    let about_html = render_markdown_safe(&read_text(&dir.join("about.md"))?);
    let contributing_html = render_markdown_safe(&read_text(&dir.join("contributing.md"))?);
    let security_html = render_markdown_safe(&read_text(&dir.join("security.md"))?);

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

fn read_toml<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<T, ContentError> {
    let raw = read_text(path)?;
    toml::from_str(&raw).map_err(|source| ContentError::Toml {
        path: path.to_path_buf(),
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
}

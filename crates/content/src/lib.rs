//! Static content loader, TOML validator, and sanitized Markdown renderer.

pub mod loader;
pub mod markdown;

pub use loader::{ContentBundle, ContentError, load_embedded, load_from_dir};
pub use markdown::render_markdown_safe;

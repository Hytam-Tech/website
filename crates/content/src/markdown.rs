use pulldown_cmark::{Options, Parser, html};

/// Converts Markdown to sanitized HTML safe for rendering with `inner_html`.
#[must_use]
pub fn render_markdown_safe(input: &str) -> String {
    let options =
        Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS;
    let parser = Parser::new_ext(input, options);
    let mut raw_html = String::new();
    html::push_html(&mut raw_html, parser);
    ammonia::clean(&raw_html)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_xss_and_keeps_safe_markdown() {
        let md = "# Hytam\n\n<script>alert(1)</script><img src=\"x\" onerror=\"alert(1)\">\n\n- [x] `Rust`";
        let out = render_markdown_safe(md);
        assert!(out.contains("<h1>Hytam</h1>"));
        assert!(out.contains("<code>Rust</code>"));
        assert!(!out.contains("<script>"));
        assert!(!out.contains("onerror"));
    }
}

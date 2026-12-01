use axum::{
    extract::Path,
    http::{StatusCode, header},
    response::IntoResponse,
};

include!(concat!(env!("OUT_DIR"), "/embedded_assets.rs"));

/// Serves a compile-time embedded asset under `prefix` when on-disk assets are absent.
pub async fn serve_embedded(prefix: &'static str, Path(rel): Path<String>) -> impl IntoResponse {
    let trimmed = rel.trim_start_matches('/');
    if trimmed.is_empty() || trimmed.contains("..") || trimmed.contains('\\') {
        return StatusCode::NOT_FOUND.into_response();
    }
    let key = format!("{prefix}/{trimmed}");
    let found = get(&key).or_else(|| {
        (key == "pkg/hytam-website_bg.wasm")
            .then(|| get("pkg/hytam-website.wasm"))
            .flatten()
    });
    let cache_control = if prefix == "pkg" {
        "no-cache"
    } else {
        "public, max-age=3600"
    };
    match found {
        Some((mime, bytes)) => (
            StatusCode::OK,
            [
                (header::CONTENT_TYPE, mime),
                (header::CACHE_CONTROL, cache_control),
            ],
            bytes,
        )
            .into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

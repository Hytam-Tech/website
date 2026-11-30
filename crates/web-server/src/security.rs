use std::net::{IpAddr, Ipv4Addr, SocketAddr};

use axum::{
    body::Body,
    extract::ConnectInfo,
    http::{HeaderValue, Request},
    middleware::Next,
    response::Response,
};
use http::header;
use leptos::{
    nonce::use_nonce,
    prelude::{IntoView, LeptosOptions, use_context},
};
use leptos_axum::ResponseOptions;
use tower_governor::{
    GovernorError, GovernorLayer, governor::GovernorConfigBuilder, key_extractor::KeyExtractor,
};

const CSP_VALUE: &str = "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self' https://github.com https://avatars.githubusercontent.com https://i.redd.it data:; font-src 'self'; connect-src 'self'; object-src 'none'; base-uri 'self'; frame-ancestors 'none'";

/// Extracts client IP from `x-forwarded-for`, `ConnectInfo<SocketAddr>`, or localhost fallback.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClientIpKeyExtractor;

impl KeyExtractor for ClientIpKeyExtractor {
    type Key = IpAddr;

    fn extract<T>(&self, req: &Request<T>) -> Result<Self::Key, GovernorError> {
        if let Some(xff) = req
            .headers()
            .get("x-forwarded-for")
            .and_then(|v| v.to_str().ok())
            && let Some(first) = xff.split(',').next()
            && let Ok(ip) = first.trim().parse::<IpAddr>()
        {
            return Ok(ip);
        }
        if let Some(ConnectInfo(addr)) = req.extensions().get::<ConnectInfo<SocketAddr>>() {
            return Ok(addr.ip());
        }
        Ok(IpAddr::V4(Ipv4Addr::LOCALHOST))
    }
}

/// Attaches a per-IP `tower_governor` rate-limiting layer with `burst` allowance.
pub fn attach_rate_limit(router: axum::Router, burst: u32) -> axum::Router {
    let config = GovernorConfigBuilder::default()
        .key_extractor(ClientIpKeyExtractor)
        .per_second(1)
        .burst_size(burst.max(1))
        .finish()
        .expect("valid governor rate limit config");
    router.layer(GovernorLayer::new(config))
}

fn csp_with_nonce(nonce: &str) -> String {
    let connect_src = if cfg!(debug_assertions) {
        "'self' ws://127.0.0.1:3001"
    } else {
        "'self'"
    };
    format!(
        "default-src 'self'; script-src 'self' 'nonce-{nonce}' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self' https://github.com https://avatars.githubusercontent.com https://i.redd.it data:; font-src 'self'; connect-src {connect_src}; object-src 'none'; base-uri 'self'; frame-ancestors 'none'"
    )
}

/// Renders the Leptos SSR shell while attaching the per-request script nonce to CSP.
pub fn shell_with_csp(options: LeptosOptions) -> impl IntoView {
    if let (Some(nonce), Some(res_opts)) = (use_nonce(), use_context::<ResponseOptions>())
        && let Ok(val) = HeaderValue::from_str(&csp_with_nonce(nonce.as_inner()))
    {
        res_opts.insert_header(header::CONTENT_SECURITY_POLICY, val);
    }
    web_app::shell(options)
}

/// Attaches defensive security headers and strict CSP fallback to all HTTP responses.
pub async fn add_security_headers(req: Request<Body>, next: Next) -> Response {
    let mut response = next.run(req).await;
    let headers = response.headers_mut();

    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(header::X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));
    headers.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("strict-origin-when-cross-origin"),
    );
    headers.insert(
        header::HeaderName::from_static("permissions-policy"),
        HeaderValue::from_static("camera=(), microphone=(), geolocation=()"),
    );
    headers
        .entry(header::CONTENT_SECURITY_POLICY)
        .or_insert(HeaderValue::from_static(CSP_VALUE));

    response
}

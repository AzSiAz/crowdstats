use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE};
use axum::response::{IntoResponse, Response};

pub const ALPINE_JS: &str =
    include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/alpine.min.js"));
pub const ALPINE_AJAX_JS: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/assets/alpine-ajax.min.js"
));
pub const APP_JS: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/app.js"));
pub const APP_CSS: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/app.css"));

fn respond(body: &'static str, content_type: &'static str) -> Response {
    (
        [
            (CONTENT_TYPE, content_type),
            (CACHE_CONTROL, "public, max-age=86400"),
        ],
        body,
    )
        .into_response()
}

pub fn alpine_js() -> Response {
    respond(ALPINE_JS, "application/javascript")
}

pub fn alpine_ajax_js() -> Response {
    respond(ALPINE_AJAX_JS, "application/javascript")
}

pub fn app_js() -> Response {
    respond(APP_JS, "application/javascript")
}

pub fn app_css() -> Response {
    respond(APP_CSS, "text/css")
}

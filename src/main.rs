mod assets;
mod config;
mod error;
mod handlers;
mod lapi;
mod state;
mod stats;
mod views;

use axum::Router;
use axum::routing::{get, post};
use tower_http::trace::TraceLayer;
use tracing_subscriber::EnvFilter;

use crate::config::Config;
use crate::error::AppError;
use crate::lapi::LapiClient;
use crate::state::AppState;

#[tokio::main]
async fn main() -> Result<(), AppError> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("info".parse().unwrap()))
        .init();

    let config = Config::from_env()?;
    let state = AppState {
        lapi: LapiClient::new(config.lapi_url, config.lapi_token),
        ignore_ip_ranges: config.ignore_ip_ranges,
    };

    let app = Router::new()
        .route("/", get(handlers::index))
        .route("/fragments/stats", get(handlers::stats_fragment))
        .route("/fragments/ip-check", get(handlers::ip_check_fragment))
        .route("/fragments/unban", post(handlers::ip_unban_fragment))
        .route("/assets/alpine.js", get(|| async { assets::alpine_js() }))
        .route(
            "/assets/alpine-ajax.js",
            get(|| async { assets::alpine_ajax_js() }),
        )
        .route("/assets/app.js", get(|| async { assets::app_js() }))
        .route("/assets/app.css", get(|| async { assets::app_css() }))
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(config.bind_addr)
        .await
        .map_err(|_| AppError::Internal)?;
    tracing::info!("listening on http://{}", config.bind_addr);
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
    )
    .await
    .map_err(|_| AppError::Internal)
}

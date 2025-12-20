use axum::extract::{ConnectInfo, Form, Query, State};
use axum::http::HeaderMap;
use axum::response::Html;
use maud::Render;
use serde::Deserialize;
use std::net::{IpAddr, SocketAddr};

use ipnet::IpNet;

use crate::error::AppError;
use crate::lapi::DecisionsQuery;
use crate::state::AppState;
use crate::stats::summarize_decisions;
use crate::views::{
    IpCheckView, IpResultContent, IpResultPanel, StatsContent, StatsPanel, index_page,
};

#[derive(Debug, Deserialize)]
pub struct IpQuery {
    pub ip: String,
}

pub async fn index(
    State(state): State<AppState>,
    headers: HeaderMap,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
) -> Result<Html<String>, AppError> {
    let client_ip =
        extract_client_ip(&headers, addr, &state.ignore_ip_ranges).map(|ip| ip.to_string());
    let page = crate::views::layout(
        "Crowdstats",
        index_page(StatsContent::Idle, IpResultContent::Empty, client_ip),
    );
    Ok(Html(page.into_string()))
}

pub async fn stats_fragment(State(state): State<AppState>) -> Html<String> {
    let stats = load_stats(&state).await;
    let fragment = StatsPanel { content: stats };
    Html(fragment.render().into_string())
}

pub async fn ip_check_fragment(
    State(state): State<AppState>,
    Query(query): Query<IpQuery>,
) -> Html<String> {
    let content = match parse_ip(&query.ip) {
        Ok(ip) => match state
            .lapi
            .get_decisions(&DecisionsQuery {
                ip: Some(ip.to_string()),
                ..Default::default()
            })
            .await
        {
            Ok(decisions) => IpResultContent::Data(IpCheckView {
                ip: ip.to_string(),
                banned: !decisions.is_empty(),
                decisions,
            }),
            Err(err) => IpResultContent::Error(format!("Failed to check IP: {err}")),
        },
        Err(err) => IpResultContent::Error(err),
    };

    let fragment = IpResultPanel { content };
    Html(fragment.render().into_string())
}

pub async fn ip_unban_fragment(
    State(state): State<AppState>,
    Form(form): Form<IpQuery>,
) -> Html<String> {
    let content = match parse_ip(&form.ip) {
        Ok(ip) => match state
            .lapi
            .delete_decisions(&DecisionsQuery {
                ip: Some(ip.to_string()),
                ..Default::default()
            })
            .await
        {
            Ok(result) => IpResultContent::Unbanned {
                ip: ip.to_string(),
                deleted: result.nb_deleted,
            },
            Err(err) => IpResultContent::Error(format!("Failed to unban IP: {err}")),
        },
        Err(err) => IpResultContent::Error(err),
    };

    let fragment = IpResultPanel { content };
    Html(fragment.render().into_string())
}

async fn load_stats(state: &AppState) -> StatsContent {
    match state.lapi.get_decisions(&DecisionsQuery::default()).await {
        Ok(decisions) => StatsContent::Data(summarize_decisions(&decisions)),
        Err(err) => StatsContent::Error(format!("{err}")),
    }
}

fn parse_ip(raw: &str) -> Result<IpAddr, String> {
    raw.trim()
        .parse::<IpAddr>()
        .map_err(|_| "Invalid IP address.".to_string())
}

fn extract_client_ip(
    headers: &HeaderMap,
    addr: SocketAddr,
    ignore_ranges: &[IpNet],
) -> Option<IpAddr> {
    if let Some(forwarded) = headers
        .get("x-forwarded-for")
        .and_then(|value| value.to_str().ok())
    {
        for part in forwarded.split(',') {
            if let Ok(ip) = part.trim().parse::<IpAddr>() {
                if is_allowed_ip(ip, ignore_ranges) {
                    return Some(ip);
                }
            }
        }
    }

    if let Some(real_ip) = headers
        .get("x-real-ip")
        .and_then(|value| value.to_str().ok())
    {
        if let Ok(ip) = real_ip.trim().parse::<IpAddr>() {
            if is_allowed_ip(ip, ignore_ranges) {
                return Some(ip);
            }
        }
    }

    let socket_ip = addr.ip();
    if is_allowed_ip(socket_ip, ignore_ranges) {
        Some(socket_ip)
    } else {
        None
    }
}

fn is_allowed_ip(ip: IpAddr, ignore_ranges: &[IpNet]) -> bool {
    if ip.is_loopback() {
        return false;
    }
    !ignore_ranges.iter().any(|range| range.contains(&ip))
}

use crate::lapi::Decision;
use crate::stats::{Counted, StatsSummary};
use chrono::{SecondsFormat, Utc};
use maud::{DOCTYPE, Markup, Render, html};

pub fn layout(title: &str, body: Markup) -> Markup {
    html! {
        (DOCTYPE)
        html lang="en" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { (title) }
                link rel="stylesheet" href="/assets/app.css";
            }
            body x-data x-cloak {
                div class="shell" {
                    header class="topbar" {
                        div class="brand" {
                            h1 { "Crowdstats" }
                            p { "CrowdSec local API stats and IP remediation." }
                        }
                    }
                    main class="content" {
                        (body)
                    }
                }
                script defer src="/assets/alpine-ajax.js" {}
                script defer src="/assets/alpine.js" {}
                script defer src="/assets/app.js" {}
            }
        }
    }
}

pub struct StatsPanel {
    pub content: StatsContent,
}

pub enum StatsContent {
    Idle,
    Data(StatsSummary),
    Error(String),
}

impl Render for StatsPanel {
    fn render(&self) -> Markup {
        let auto_refresh = matches!(self.content, StatsContent::Idle);
        html! {
            div class="panel panel--stats" id="stats" {
                div class="panel-header" {
                    h2 { "Decision stats" }
                    (refresh_form(auto_refresh))
                }
                @match &self.content {
                    StatsContent::Idle => {
                        p class="muted" { "Loading decision stats…" }
                    }
                    StatsContent::Data(summary) => {
                        div class="controls" {
                            span class="badge" { "updated" }
                            span class="muted" { (summary.generated_at.to_rfc3339_opts(SecondsFormat::Secs, true)) }
                        }
                        div class="grid" {
                            (stat_card("Total active decisions", summary.total))
                            (stat_list("Top decision types", &summary.by_type))
                            (stat_list("Top scopes", &summary.by_scope))
                            (stat_list("Top scenarios", &summary.by_scenario))
                        }
                    }
                    StatsContent::Error(message) => {
                        div class="notice error" { "Failed to load stats: " (message) }
                    }
                }
            }
        }
    }
}

pub struct IpResultPanel {
    pub content: IpResultContent,
}

pub enum IpResultContent {
    Empty,
    Data(IpCheckView),
    Unbanned { ip: String, deleted: Option<String> },
    Error(String),
}

pub struct IpCheckView {
    pub ip: String,
    pub banned: bool,
    pub decisions: Vec<Decision>,
}

impl Render for IpResultPanel {
    fn render(&self) -> Markup {
        html! {
            div class="panel panel--ip" id="ip-result" {
                h2 { "IP status" }
                (render_ip_content(&self.content))
            }
        }
    }
}

pub fn index_page(
    stats: StatsContent,
    ip_result: IpResultContent,
    prefill_ip: Option<String>,
) -> Markup {
    let has_prefill = prefill_ip
        .as_ref()
        .map(|ip| !ip.trim().is_empty())
        .unwrap_or(false);
    html! {
        section class="dashboard-grid" {
            div class="stack" {
                (StatsPanel { content: stats })
            }
            div class="stack" {
                section class="panel panel--form" {
                    h2 { "Check an IP" }
                    form x-target="ip-result" x-init=(if has_prefill { "$nextTick(() => $el.requestSubmit())" } else { "" }) action="/fragments/ip-check" method="get" class="controls" {
                        @if let Some(ip) = prefill_ip.as_ref() {
                            input type="text" name="ip" value=(ip) placeholder="203.0.113.5" required;
                        } @else {
                            input type="text" name="ip" placeholder="203.0.113.5" required;
                        }
                        button type="submit" { "Check" }
                    }
                }
                (IpResultPanel { content: ip_result })
            }
        }
    }
}

fn stat_card(label: &str, value: usize) -> Markup {
    html! {
        div class="card" {
            h3 { (label) }
            div class="value" { (value) }
        }
    }
}

fn stat_list(label: &str, items: &[Counted]) -> Markup {
    html! {
        div class="card" {
            h3 { (label) }
            @if items.is_empty() {
                p class="muted" { "No data" }
            } @else {
                ul class="list" {
                    @for item in items.iter().take(6) {
                        li {
                            span { (&item.key) }
                            span class="badge" { (item.count) }
                        }
                    }
                }
            }
        }
    }
}

fn render_ip_content(content: &IpResultContent) -> Markup {
    match content {
        IpResultContent::Empty => html! {
            div class="ip-empty" {
                p class="muted" { "Enter an IP to see active decisions." }
                div class="ip-hint" {
                    span class="badge" { "Tip" }
                    span class="muted" { "Paste an IP and hit Check to pull live decisions." }
                }
            }
        },
        IpResultContent::Unbanned { ip, deleted } => html! {
            div class="ip-card" {
                div class="ip-header" {
                    div class="ip-identity" {
                        span class="label" { "IP" }
                        span class="pill" { (ip) }
                    }
                    span class="status-badge status-badge--good" { "Cleared" }
                }
                div class="notice good" {
                    "Removed decisions for " strong { (ip) }
                    @if let Some(count) = deleted { " (" (count) " deleted)" }
                }
                p class="muted" { "Re-check to confirm no active decisions remain." }
            }
        },
        IpResultContent::Error(message) => html! {
            div class="notice error" { (message) }
        },
        IpResultContent::Data(result) => {
            let decision_count = result.decisions.len();
            let top_type = top_value(&result.decisions, |d| d.decision_type.as_deref());
            let top_scenario = top_value(&result.decisions, |d| d.scenario.as_deref());
            let next_expiry = format_next_expiry(&result.decisions);
            html! {
                div class="ip-card ip-card--compact" {
                    div class="ip-header" {
                        div class="ip-row" {
                            span class="label" { "IP" }
                            span class="value value--pill" { (&result.ip) }
                        }
                        @if result.banned {
                            span class="status-badge status-badge--bad" { "Banned" }
                        } @else {
                            span class="status-badge status-badge--good" { "Clear" }
                        }
                    }
                    div class="ip-meta" {
                        div class="ip-meta-item" {
                            span class="label" { "Decisions" }
                            span class="value" { (decision_count) }
                        }
                        div class="ip-meta-item" {
                            span class="label" { "Top type" }
                            span class="value" { (format_top(top_type)) }
                        }
                        div class="ip-meta-item" {
                            span class="label" { "Top scenario" }
                            span class="value" { (format_top(top_scenario)) }
                        }
                        div class="ip-meta-item" {
                            span class="label" { "Next expiry" }
                            span class="value" { (next_expiry) }
                        }
                    }
                    @if result.banned {
                        div class="ip-actions" {
                            form x-target="ip-result" action="/fragments/unban" method="post" {
                                input type="hidden" name="ip" value=(result.ip);
                                button type="submit" class="danger" { "Unban IP" }
                            }
                            span class="muted" { "Removes all active decisions for this IP." }
                        }
                    } @else {
                        div class="notice" { "No active decisions for " strong { (&result.ip) } }
                    }
                    @if !result.decisions.is_empty() {
                        details class="ip-details" {
                            summary { "View decisions (" (decision_count) ")" }
                            table class="table" {
                                thead {
                                    tr {
                                        th { "Type" }
                                        th { "Scope" }
                                        th { "Value" }
                                        th { "Scenario" }
                                        th { "Until" }
                                    }
                                }
                                tbody {
                                    @for decision in &result.decisions {
                                        tr {
                                            td { (decision.decision_type.as_deref().unwrap_or("-")) }
                                            td { (decision.scope.as_deref().unwrap_or("-")) }
                                            td { (decision.value.as_deref().unwrap_or("-")) }
                                            td { (decision.scenario.as_deref().unwrap_or("-")) }
                                            td { (format_until(decision)) }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn top_value<F>(decisions: &[Decision], field: F) -> Option<(String, usize)>
where
    F: Fn(&Decision) -> Option<&str>,
{
    let mut counts = std::collections::HashMap::<String, usize>::new();
    for decision in decisions {
        if let Some(value) = field(decision) {
            if !value.is_empty() {
                *counts.entry(value.to_string()).or_default() += 1;
            }
        }
    }
    let mut items: Vec<(String, usize)> = counts.into_iter().collect();
    items.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    items.into_iter().next()
}

fn format_top(value: Option<(String, usize)>) -> String {
    match value {
        Some((key, count)) => format!("{key} ({count})"),
        None => "-".to_string(),
    }
}

fn refresh_form(auto_refresh: bool) -> Markup {
    if auto_refresh {
        html! {
            form id="stats-refresh" x-target="stats" x-init="$nextTick(() => $el.requestSubmit())" action="/fragments/stats" method="get" {
                button type="submit" class="secondary" { "Refresh" }
            }
        }
    } else {
        html! {
            form id="stats-refresh" x-target="stats" action="/fragments/stats" method="get" {
                button type="submit" class="secondary" { "Refresh" }
            }
        }
    }
}

fn format_until(decision: &Decision) -> String {
    let raw = decision.until.as_deref().unwrap_or("").trim();
    if !raw.is_empty() && raw != "0001-01-01T00:00:00Z" {
        if let Ok(parsed) = chrono::DateTime::parse_from_rfc3339(raw) {
            let utc = parsed.with_timezone(&Utc);
            return format!("{} UTC", utc.format("%Y-%m-%d %H:%M"));
        }
        return raw.to_string();
    }
    if let Some(duration) = decision.duration.as_deref() {
        if !duration.trim().is_empty() {
            return duration.to_string();
        }
    }
    "-".to_string()
}

fn format_next_expiry(decisions: &[Decision]) -> String {
    if let Some(next) = earliest_until(decisions) {
        return format!("{} UTC", next.format("%Y-%m-%d %H:%M"));
    }
    if let Some(duration) = first_duration(decisions) {
        return duration;
    }
    "-".to_string()
}

fn earliest_until(decisions: &[Decision]) -> Option<chrono::DateTime<Utc>> {
    let mut earliest: Option<chrono::DateTime<Utc>> = None;
    for decision in decisions {
        let raw = decision.until.as_deref().unwrap_or("").trim();
        if raw.is_empty() || raw == "0001-01-01T00:00:00Z" {
            continue;
        }
        if let Ok(parsed) = chrono::DateTime::parse_from_rfc3339(raw) {
            let utc = parsed.with_timezone(&Utc);
            earliest = match earliest {
                Some(current) => Some(std::cmp::min(current, utc)),
                None => Some(utc),
            };
        }
    }
    earliest
}

fn first_duration(decisions: &[Decision]) -> Option<String> {
    decisions
        .iter()
        .filter_map(|decision| decision.duration.as_deref())
        .map(str::trim)
        .find(|value| !value.is_empty())
        .map(|value| value.to_string())
}

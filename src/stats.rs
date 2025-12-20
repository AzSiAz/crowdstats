use crate::lapi::Decision;
use chrono::{DateTime, Utc};
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct Counted {
    pub key: String,
    pub count: usize,
}

#[derive(Debug, Clone)]
pub struct StatsSummary {
    pub total: usize,
    pub by_type: Vec<Counted>,
    pub by_scope: Vec<Counted>,
    pub by_scenario: Vec<Counted>,
    pub generated_at: DateTime<Utc>,
}

pub fn summarize_decisions(decisions: &[Decision]) -> StatsSummary {
    let mut by_type = HashMap::<String, usize>::new();
    let mut by_scope = HashMap::<String, usize>::new();
    let mut by_scenario = HashMap::<String, usize>::new();

    for decision in decisions {
        if let Some(kind) = decision.decision_type.as_ref() {
            *by_type.entry(kind.clone()).or_default() += 1;
        }
        if let Some(scope) = decision.scope.as_ref() {
            *by_scope.entry(scope.clone()).or_default() += 1;
        }
        if let Some(scenario) = decision.scenario.as_ref() {
            *by_scenario.entry(scenario.clone()).or_default() += 1;
        }
    }

    StatsSummary {
        total: decisions.len(),
        by_type: sorted_counts(by_type),
        by_scope: sorted_counts(by_scope),
        by_scenario: sorted_counts(by_scenario),
        generated_at: Utc::now(),
    }
}

fn sorted_counts(map: HashMap<String, usize>) -> Vec<Counted> {
    let mut items: Vec<Counted> = map
        .into_iter()
        .map(|(key, count)| Counted { key, count })
        .collect();
    items.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.key.cmp(&b.key)));
    items
}

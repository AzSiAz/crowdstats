use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Decision {
    pub id: Option<i64>,
    pub origin: Option<String>,
    #[serde(rename = "type")]
    pub decision_type: Option<String>,
    pub scope: Option<String>,
    pub value: Option<String>,
    pub duration: Option<String>,
    pub until: Option<String>,
    pub scenario: Option<String>,
    pub simulated: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DeleteDecisionResponse {
    #[serde(rename = "nbDeleted")]
    pub nb_deleted: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct DecisionsQuery {
    pub scope: Option<String>,
    pub value: Option<String>,
    #[serde(rename = "type")]
    pub decision_type: Option<String>,
    pub ip: Option<String>,
    pub range: Option<String>,
    pub contains: Option<bool>,
    pub origins: Option<String>,
    pub scenarios_containing: Option<String>,
    pub scenarios_not_containing: Option<String>,
}

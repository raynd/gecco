use serde::Deserialize;
use std::collections::HashMap;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FigmaVariablesResponse {
    pub status: Option<u16>,
    pub error: Option<bool>,
    pub meta: FigmaVariablesMeta,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FigmaVariablesMeta {
    #[serde(default)]
    pub variable_collections: HashMap<String, FigmaVariableCollection>,
    #[serde(default)]
    pub variables: HashMap<String, FigmaVariable>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FigmaVariableCollection {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub modes: Vec<FigmaMode>,
    pub default_mode_id: String,
    #[serde(default)]
    pub variable_ids: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FigmaMode {
    pub mode_id: String,
    pub name: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FigmaVariable {
    pub id: String,
    pub name: String,
    pub variable_collection_id: String,
    pub resolved_type: String,
    #[serde(default)]
    pub scopes: Vec<String>,
    #[serde(default)]
    pub values_by_mode: HashMap<String, serde_json::Value>,
    pub hidden_from_publishing: Option<bool>,
    pub description: Option<String>,
}

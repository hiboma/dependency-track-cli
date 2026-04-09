use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize)]
pub struct BomSubmitRequest {
    pub project: String,
    #[serde(rename = "autoCreate")]
    pub auto_create: bool,
    #[serde(rename = "projectName", skip_serializing_if = "Option::is_none")]
    pub project_name: Option<String>,
    #[serde(rename = "projectVersion", skip_serializing_if = "Option::is_none")]
    pub project_version: Option<String>,
    #[serde(rename = "parentName", skip_serializing_if = "Option::is_none")]
    pub parent_name: Option<String>,
    #[serde(rename = "parentVersion", skip_serializing_if = "Option::is_none")]
    pub parent_version: Option<String>,
    #[serde(rename = "parentUUID", skip_serializing_if = "Option::is_none")]
    pub parent_uuid: Option<String>,
    #[serde(rename = "isLatest", skip_serializing_if = "Option::is_none")]
    pub is_latest: Option<bool>,
    pub bom: String, // base64 encoded
}

#[derive(Debug, Serialize, Deserialize)]
pub struct BomUploadResponse {
    pub token: String,
}

#[derive(Debug, Deserialize)]
pub struct IsTokenBeingProcessedResponse {
    pub processing: bool,
}

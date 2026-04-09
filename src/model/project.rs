use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use tabled::Tabled;

#[derive(Debug, Serialize, Deserialize)]
pub struct Project {
    pub uuid: String,
    pub name: String,
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub classifier: Option<String>,
    #[serde(default)]
    pub active: Option<bool>,
    #[serde(
        default,
        rename = "lastBomImport",
        skip_serializing_if = "Option::is_none"
    )]
    pub last_bom_import: Option<f64>,
    #[serde(
        default,
        rename = "lastBomImportFormat",
        skip_serializing_if = "Option::is_none"
    )]
    pub last_bom_import_format: Option<String>,
    #[serde(default)]
    pub tags: Option<Vec<Tag>>,
    #[serde(default)]
    pub metrics: Option<ProjectMetricsEmbed>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Tag {
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ProjectMetricsEmbed {
    #[serde(default)]
    pub critical: Option<i64>,
    #[serde(default)]
    pub high: Option<i64>,
    #[serde(default)]
    pub medium: Option<i64>,
    #[serde(default)]
    pub low: Option<i64>,
    #[serde(default)]
    pub unassigned: Option<i64>,
    #[serde(default)]
    pub vulnerabilities: Option<i64>,
    #[serde(default)]
    pub components: Option<i64>,
}

#[derive(Tabled)]
pub struct ProjectRow {
    #[tabled(rename = "UUID")]
    pub uuid: String,
    #[tabled(rename = "Name")]
    pub name: String,
    #[tabled(rename = "Version")]
    pub version: String,
    #[tabled(rename = "Active")]
    pub active: String,
    #[tabled(rename = "Components")]
    pub components: String,
    #[tabled(rename = "Vulns")]
    pub vulns: String,
    #[tabled(rename = "Last BOM Import")]
    pub last_bom_import: String,
}

fn format_epoch_millis(epoch_millis: Option<f64>) -> String {
    match epoch_millis {
        Some(ms) => {
            let secs = (ms / 1000.0) as i64;
            let nanos = ((ms % 1000.0) * 1_000_000.0) as u32;
            DateTime::<Utc>::from_timestamp(secs, nanos)
                .map(|dt| dt.format("%Y-%m-%d").to_string())
                .unwrap_or_default()
        }
        None => String::new(),
    }
}

impl From<&Project> for ProjectRow {
    fn from(p: &Project) -> Self {
        let metrics = p.metrics.as_ref();
        ProjectRow {
            uuid: p.uuid.clone(),
            name: p.name.clone(),
            version: p.version.clone().unwrap_or_default(),
            active: p.active.map(|a| a.to_string()).unwrap_or_default(),
            components: metrics
                .and_then(|m| m.components)
                .map(|c| c.to_string())
                .unwrap_or_default(),
            vulns: metrics
                .and_then(|m| m.vulnerabilities)
                .map(|v| v.to_string())
                .unwrap_or_default(),
            last_bom_import: format_epoch_millis(p.last_bom_import),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct CreateProjectRequest {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub classifier: Option<String>,
    pub active: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent: Option<ParentRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<Tag>>,
}

#[derive(Debug, Serialize)]
pub struct ParentRef {
    pub uuid: String,
}

#[derive(Debug, Serialize)]
pub struct CloneProjectRequest {
    pub project: String,
    pub version: String,
    #[serde(rename = "includeTags", skip_serializing_if = "Option::is_none")]
    pub include_tags: Option<bool>,
    #[serde(rename = "includeProperties", skip_serializing_if = "Option::is_none")]
    pub include_properties: Option<bool>,
    #[serde(
        rename = "includeDependencies",
        skip_serializing_if = "Option::is_none"
    )]
    pub include_dependencies: Option<bool>,
    #[serde(rename = "includeComponents", skip_serializing_if = "Option::is_none")]
    pub include_components: Option<bool>,
    #[serde(rename = "includeServices", skip_serializing_if = "Option::is_none")]
    pub include_services: Option<bool>,
    #[serde(
        rename = "includeAuditHistory",
        skip_serializing_if = "Option::is_none"
    )]
    pub include_audit_history: Option<bool>,
    #[serde(rename = "includeACL", skip_serializing_if = "Option::is_none")]
    pub include_acl: Option<bool>,
    #[serde(
        rename = "includePolicyViolations",
        skip_serializing_if = "Option::is_none"
    )]
    pub include_policy_violations: Option<bool>,
    #[serde(rename = "makeCloneLatest", skip_serializing_if = "Option::is_none")]
    pub make_clone_latest: Option<bool>,
}

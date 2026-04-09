use serde::{Deserialize, Serialize};
use tabled::Tabled;

use super::component::Component;
use super::vulnerability::Vulnerability;

#[derive(Debug, Serialize, Deserialize)]
pub struct Finding {
    pub component: Component,
    pub vulnerability: Vulnerability,
    #[serde(default)]
    pub analysis: Option<Analysis>,
    #[serde(default)]
    pub attribution: Option<FindingAttribution>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Analysis {
    #[serde(default)]
    pub state: Option<String>,
    #[serde(default, rename = "isSuppressed")]
    pub is_suppressed: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct FindingAttribution {
    #[serde(default, rename = "analyzerIdentity")]
    pub analyzer_identity: Option<String>,
    #[serde(default, rename = "attributedOn")]
    pub attributed_on: Option<f64>,
}

#[derive(Tabled)]
pub struct FindingRow {
    #[tabled(rename = "Component")]
    pub component: String,
    #[tabled(rename = "Version")]
    pub version: String,
    #[tabled(rename = "Vuln ID")]
    pub vuln_id: String,
    #[tabled(rename = "Severity")]
    pub severity: String,
    #[tabled(rename = "CVSS v3")]
    pub cvss_v3: String,
    #[tabled(rename = "State")]
    pub state: String,
}

impl From<&Finding> for FindingRow {
    fn from(f: &Finding) -> Self {
        FindingRow {
            component: f.component.name.clone(),
            version: f.component.version.clone().unwrap_or_default(),
            vuln_id: f.vulnerability.vuln_id.clone(),
            severity: f.vulnerability.severity.clone().unwrap_or_default(),
            cvss_v3: f
                .vulnerability
                .cvss_v3_base_score
                .map(|s| format!("{s:.1}"))
                .unwrap_or_default(),
            state: f
                .analysis
                .as_ref()
                .and_then(|a| a.state.clone())
                .unwrap_or_default(),
        }
    }
}

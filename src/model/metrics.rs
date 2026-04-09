use serde::{Deserialize, Serialize};
use tabled::Tabled;

#[derive(Debug, Serialize, Deserialize)]
pub struct ProjectMetrics {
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
    #[serde(default, rename = "vulnerableComponents")]
    pub vulnerable_components: Option<i64>,
    #[serde(default)]
    pub components: Option<i64>,
    #[serde(default)]
    pub suppressed: Option<i64>,
    #[serde(default, rename = "findingsTotal")]
    pub findings_total: Option<i64>,
    #[serde(default, rename = "findingsAudited")]
    pub findings_audited: Option<i64>,
    #[serde(default, rename = "findingsUnaudited")]
    pub findings_unaudited: Option<i64>,
    #[serde(default, rename = "inheritedRiskScore")]
    pub inherited_risk_score: Option<f64>,
    #[serde(default, rename = "policyViolationsFail")]
    pub policy_violations_fail: Option<i64>,
    #[serde(default, rename = "policyViolationsWarn")]
    pub policy_violations_warn: Option<i64>,
    #[serde(default, rename = "policyViolationsInfo")]
    pub policy_violations_info: Option<i64>,
    #[serde(default, rename = "policyViolationsTotal")]
    pub policy_violations_total: Option<i64>,
}

#[derive(Tabled)]
pub struct MetricsRow {
    #[tabled(rename = "Metric")]
    pub metric: String,
    #[tabled(rename = "Value")]
    pub value: String,
}

impl ProjectMetrics {
    pub fn to_rows(&self) -> Vec<MetricsRow> {
        vec![
            MetricsRow {
                metric: "Critical".to_string(),
                value: self.critical.map(|v| v.to_string()).unwrap_or_default(),
            },
            MetricsRow {
                metric: "High".to_string(),
                value: self.high.map(|v| v.to_string()).unwrap_or_default(),
            },
            MetricsRow {
                metric: "Medium".to_string(),
                value: self.medium.map(|v| v.to_string()).unwrap_or_default(),
            },
            MetricsRow {
                metric: "Low".to_string(),
                value: self.low.map(|v| v.to_string()).unwrap_or_default(),
            },
            MetricsRow {
                metric: "Unassigned".to_string(),
                value: self.unassigned.map(|v| v.to_string()).unwrap_or_default(),
            },
            MetricsRow {
                metric: "Total Vulnerabilities".to_string(),
                value: self
                    .vulnerabilities
                    .map(|v| v.to_string())
                    .unwrap_or_default(),
            },
            MetricsRow {
                metric: "Components".to_string(),
                value: self.components.map(|v| v.to_string()).unwrap_or_default(),
            },
            MetricsRow {
                metric: "Vulnerable Components".to_string(),
                value: self
                    .vulnerable_components
                    .map(|v| v.to_string())
                    .unwrap_or_default(),
            },
            MetricsRow {
                metric: "Findings (Total)".to_string(),
                value: self
                    .findings_total
                    .map(|v| v.to_string())
                    .unwrap_or_default(),
            },
            MetricsRow {
                metric: "Findings (Audited)".to_string(),
                value: self
                    .findings_audited
                    .map(|v| v.to_string())
                    .unwrap_or_default(),
            },
            MetricsRow {
                metric: "Findings (Unaudited)".to_string(),
                value: self
                    .findings_unaudited
                    .map(|v| v.to_string())
                    .unwrap_or_default(),
            },
            MetricsRow {
                metric: "Inherited Risk Score".to_string(),
                value: self
                    .inherited_risk_score
                    .map(|v| format!("{v:.1}"))
                    .unwrap_or_default(),
            },
            MetricsRow {
                metric: "Policy Violations (Total)".to_string(),
                value: self
                    .policy_violations_total
                    .map(|v| v.to_string())
                    .unwrap_or_default(),
            },
            MetricsRow {
                metric: "Suppressed".to_string(),
                value: self.suppressed.map(|v| v.to_string()).unwrap_or_default(),
            },
        ]
    }
}

pub type PortfolioMetrics = ProjectMetrics;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use tabled::Tabled;

#[derive(Debug, Serialize, Deserialize)]
pub struct PolicyViolation {
    pub uuid: String,
    #[serde(default, rename = "type")]
    pub violation_type: Option<String>,
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub timestamp: Option<f64>,
    #[serde(default)]
    pub component: Option<ViolationComponent>,
    #[serde(default, rename = "policyCondition")]
    pub policy_condition: Option<PolicyCondition>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ViolationComponent {
    #[serde(default)]
    pub uuid: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub group: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PolicyCondition {
    #[serde(default)]
    pub uuid: Option<String>,
    #[serde(default)]
    pub subject: Option<String>,
    #[serde(default)]
    pub operator: Option<String>,
    #[serde(default)]
    pub value: Option<String>,
    #[serde(default)]
    pub policy: Option<Policy>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Policy {
    #[serde(default)]
    pub uuid: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default, rename = "violationState")]
    pub violation_state: Option<String>,
}

#[derive(Tabled)]
pub struct PolicyViolationRow {
    #[tabled(rename = "Type")]
    pub violation_type: String,
    #[tabled(rename = "Component")]
    pub component: String,
    #[tabled(rename = "Version")]
    pub version: String,
    #[tabled(rename = "Policy")]
    pub policy: String,
    #[tabled(rename = "Condition")]
    pub condition: String,
    #[tabled(rename = "Timestamp")]
    pub timestamp: String,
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

impl From<&PolicyViolation> for PolicyViolationRow {
    fn from(v: &PolicyViolation) -> Self {
        let component_name = v
            .component
            .as_ref()
            .and_then(|c| c.name.clone())
            .unwrap_or_default();
        let version = v
            .component
            .as_ref()
            .and_then(|c| c.version.clone())
            .unwrap_or_default();
        let policy_name = v
            .policy_condition
            .as_ref()
            .and_then(|pc| pc.policy.as_ref())
            .and_then(|p| p.name.clone())
            .unwrap_or_default();
        let condition = v
            .policy_condition
            .as_ref()
            .map(|pc| {
                format!(
                    "{} {} {}",
                    pc.subject.as_deref().unwrap_or(""),
                    pc.operator.as_deref().unwrap_or(""),
                    pc.value.as_deref().unwrap_or("")
                )
                .trim()
                .to_string()
            })
            .unwrap_or_default();

        PolicyViolationRow {
            violation_type: v.violation_type.clone().unwrap_or_default(),
            component: component_name,
            version,
            policy: policy_name,
            condition,
            timestamp: format_epoch_millis(v.timestamp),
        }
    }
}

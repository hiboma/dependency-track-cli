use serde::{Deserialize, Serialize};
use tabled::Tabled;

#[derive(Debug, Serialize, Deserialize)]
pub struct About {
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub timestamp: Option<String>,
    #[serde(default)]
    pub uuid: Option<String>,
    #[serde(default, rename = "systemUuid")]
    pub system_uuid: Option<String>,
    #[serde(default)]
    pub application: Option<String>,
    #[serde(default)]
    pub framework: Option<Framework>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Framework {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub uuid: Option<String>,
    #[serde(default)]
    pub timestamp: Option<String>,
}

#[derive(Tabled)]
pub struct AboutRow {
    #[tabled(rename = "Field")]
    pub field: String,
    #[tabled(rename = "Value")]
    pub value: String,
}

impl About {
    pub fn to_rows(&self) -> Vec<AboutRow> {
        let mut rows = vec![
            AboutRow {
                field: "Application".to_string(),
                value: self.application.clone().unwrap_or_default(),
            },
            AboutRow {
                field: "Version".to_string(),
                value: self.version.clone().unwrap_or_default(),
            },
            AboutRow {
                field: "Timestamp".to_string(),
                value: self.timestamp.clone().unwrap_or_default(),
            },
            AboutRow {
                field: "UUID".to_string(),
                value: self.uuid.clone().unwrap_or_default(),
            },
            AboutRow {
                field: "System UUID".to_string(),
                value: self.system_uuid.clone().unwrap_or_default(),
            },
        ];
        if let Some(ref fw) = self.framework {
            rows.push(AboutRow {
                field: "Framework".to_string(),
                value: format!(
                    "{} {}",
                    fw.name.as_deref().unwrap_or(""),
                    fw.version.as_deref().unwrap_or("")
                )
                .trim()
                .to_string(),
            });
        }
        rows
    }
}

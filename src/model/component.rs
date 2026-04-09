use serde::{Deserialize, Serialize};
use tabled::Tabled;

#[derive(Debug, Serialize, Deserialize)]
pub struct Component {
    pub uuid: String,
    #[serde(default)]
    pub group: Option<String>,
    pub name: String,
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub classifier: Option<String>,
    #[serde(default)]
    pub purl: Option<String>,
    #[serde(default)]
    pub license: Option<String>,
    #[serde(default, rename = "licenseExpression")]
    pub license_expression: Option<String>,
}

#[derive(Tabled)]
pub struct ComponentRow {
    #[tabled(rename = "UUID")]
    pub uuid: String,
    #[tabled(rename = "Group")]
    pub group: String,
    #[tabled(rename = "Name")]
    pub name: String,
    #[tabled(rename = "Version")]
    pub version: String,
    #[tabled(rename = "License")]
    pub license: String,
    #[tabled(rename = "PURL")]
    pub purl: String,
}

impl From<&Component> for ComponentRow {
    fn from(c: &Component) -> Self {
        ComponentRow {
            uuid: c.uuid.clone(),
            group: c.group.clone().unwrap_or_default(),
            name: c.name.clone(),
            version: c.version.clone().unwrap_or_default(),
            license: c
                .license_expression
                .clone()
                .or_else(|| c.license.clone())
                .unwrap_or_default(),
            purl: c
                .purl
                .as_deref()
                .map(|p| {
                    if p.len() > 50 {
                        format!("{}...", &p[..47])
                    } else {
                        p.to_string()
                    }
                })
                .unwrap_or_default(),
        }
    }
}

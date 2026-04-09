use serde::{Deserialize, Serialize};
use tabled::Tabled;

#[derive(Debug, Serialize, Deserialize)]
pub struct License {
    pub uuid: String,
    pub name: String,
    #[serde(default, rename = "licenseId")]
    pub license_id: Option<String>,
    #[serde(default, rename = "licenseText")]
    pub license_text: Option<String>,
    #[serde(default, rename = "licenseComments")]
    pub license_comments: Option<String>,
    #[serde(default, rename = "isOsiApproved")]
    pub is_osi_approved: Option<bool>,
    #[serde(default, rename = "isFsfLibre")]
    pub is_fsf_libre: Option<bool>,
    #[serde(default, rename = "isDeprecatedLicenseId")]
    pub is_deprecated_license_id: Option<bool>,
    #[serde(default, rename = "isCustomLicense")]
    pub is_custom_license: Option<bool>,
    #[serde(default, rename = "seeAlso")]
    pub see_also: Option<Vec<String>>,
}

#[derive(Tabled)]
pub struct LicenseRow {
    #[tabled(rename = "License ID")]
    pub license_id: String,
    #[tabled(rename = "Name")]
    pub name: String,
    #[tabled(rename = "OSI")]
    pub osi: String,
    #[tabled(rename = "FSF")]
    pub fsf: String,
    #[tabled(rename = "Deprecated")]
    pub deprecated: String,
}

impl From<&License> for LicenseRow {
    fn from(l: &License) -> Self {
        LicenseRow {
            license_id: l.license_id.clone().unwrap_or_default(),
            name: {
                let n = &l.name;
                if n.len() > 50 {
                    format!("{}...", &n[..47])
                } else {
                    n.clone()
                }
            },
            osi: l
                .is_osi_approved
                .map(|v| if v { "Yes" } else { "No" }.to_string())
                .unwrap_or_default(),
            fsf: l
                .is_fsf_libre
                .map(|v| if v { "Yes" } else { "No" }.to_string())
                .unwrap_or_default(),
            deprecated: l
                .is_deprecated_license_id
                .map(|v| if v { "Yes" } else { "No" }.to_string())
                .unwrap_or_default(),
        }
    }
}

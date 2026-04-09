use serde::{Deserialize, Serialize};
use tabled::Tabled;

#[derive(Debug, Serialize, Deserialize)]
pub struct AnalysisResponse {
    #[serde(default, rename = "analysisState")]
    pub analysis_state: Option<String>,
    #[serde(default, rename = "analysisJustification")]
    pub analysis_justification: Option<String>,
    #[serde(default, rename = "analysisResponse")]
    pub analysis_response: Option<String>,
    #[serde(default, rename = "analysisDetails")]
    pub analysis_details: Option<String>,
    #[serde(default, rename = "analysisComments")]
    pub analysis_comments: Option<Vec<AnalysisComment>>,
    #[serde(default, rename = "isSuppressed")]
    pub is_suppressed: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AnalysisComment {
    #[serde(default)]
    pub timestamp: Option<f64>,
    #[serde(default)]
    pub comment: Option<String>,
    #[serde(default)]
    pub commenter: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct AnalysisRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
    pub component: String,
    pub vulnerability: String,
    #[serde(skip_serializing_if = "Option::is_none", rename = "analysisState")]
    pub analysis_state: Option<String>,
    #[serde(
        skip_serializing_if = "Option::is_none",
        rename = "analysisJustification"
    )]
    pub analysis_justification: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", rename = "analysisResponse")]
    pub analysis_response: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", rename = "analysisDetails")]
    pub analysis_details: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suppressed: Option<bool>,
}

#[derive(Tabled)]
pub struct AnalysisRow {
    #[tabled(rename = "Field")]
    pub field: String,
    #[tabled(rename = "Value")]
    pub value: String,
}

impl AnalysisResponse {
    pub fn to_rows(&self) -> Vec<AnalysisRow> {
        vec![
            AnalysisRow {
                field: "State".to_string(),
                value: self.analysis_state.clone().unwrap_or_default(),
            },
            AnalysisRow {
                field: "Justification".to_string(),
                value: self.analysis_justification.clone().unwrap_or_default(),
            },
            AnalysisRow {
                field: "Response".to_string(),
                value: self.analysis_response.clone().unwrap_or_default(),
            },
            AnalysisRow {
                field: "Details".to_string(),
                value: self.analysis_details.clone().unwrap_or_default(),
            },
            AnalysisRow {
                field: "Suppressed".to_string(),
                value: self
                    .is_suppressed
                    .map(|v| v.to_string())
                    .unwrap_or_default(),
            },
        ]
    }
}

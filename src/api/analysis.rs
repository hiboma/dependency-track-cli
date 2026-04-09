use anyhow::Result;

use crate::client::DtClient;
use crate::model::analysis::{AnalysisRequest, AnalysisResponse};

pub async fn get(
    client: &DtClient,
    component: &str,
    vulnerability: &str,
    project: Option<&str>,
) -> Result<AnalysisResponse> {
    let mut query: Vec<(&str, &str)> =
        vec![("component", component), ("vulnerability", vulnerability)];
    if let Some(p) = project {
        query.push(("project", p));
    }
    let resp = client.get_with_query("/api/v1/analysis", &query).await?;
    let analysis: AnalysisResponse = resp.json().await?;
    Ok(analysis)
}

pub async fn update(client: &DtClient, req: &AnalysisRequest) -> Result<AnalysisResponse> {
    let resp = client.put("/api/v1/analysis", req).await?;
    let analysis: AnalysisResponse = resp.json().await?;
    Ok(analysis)
}

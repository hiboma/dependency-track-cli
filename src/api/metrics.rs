use anyhow::Result;

use crate::client::DtClient;
use crate::model::metrics::{PortfolioMetrics, ProjectMetrics};

pub async fn project_current(client: &DtClient, project_uuid: &str) -> Result<ProjectMetrics> {
    let resp = client
        .get(&format!("/api/v1/metrics/project/{project_uuid}/current"))
        .await?;
    let metrics: ProjectMetrics = resp.json().await?;
    Ok(metrics)
}

pub async fn portfolio_current(client: &DtClient) -> Result<PortfolioMetrics> {
    let resp = client.get("/api/v1/metrics/portfolio/current").await?;
    let metrics: PortfolioMetrics = resp.json().await?;
    Ok(metrics)
}

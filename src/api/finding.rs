use anyhow::Result;

use crate::client::DtClient;
use crate::model::bom::BomUploadResponse;
use crate::model::finding::Finding;

#[allow(dead_code)]
pub async fn list_by_project(client: &DtClient, project_uuid: &str) -> Result<Vec<Finding>> {
    let resp = client
        .get(&format!("/api/v1/finding/project/{project_uuid}"))
        .await?;
    let findings: Vec<Finding> = resp.json().await?;
    Ok(findings)
}

pub async fn analyze_project(client: &DtClient, project_uuid: &str) -> Result<BomUploadResponse> {
    let resp = client
        .post(
            &format!("/api/v1/finding/project/{project_uuid}/analyze"),
            &serde_json::Value::Null,
        )
        .await?;
    let token: BomUploadResponse = resp.json().await?;
    Ok(token)
}

pub async fn export_project(client: &DtClient, project_uuid: &str) -> Result<String> {
    let resp = client
        .get(&format!("/api/v1/finding/project/{project_uuid}/export"))
        .await?;
    let body = resp.text().await?;
    Ok(body)
}

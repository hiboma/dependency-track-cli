use anyhow::Result;

use crate::client::DtClient;
use crate::model::violation::PolicyViolation;

#[allow(dead_code)]
pub async fn list_by_project(
    client: &DtClient,
    project_uuid: &str,
) -> Result<Vec<PolicyViolation>> {
    let resp = client
        .get(&format!("/api/v1/violation/project/{project_uuid}"))
        .await?;
    let violations: Vec<PolicyViolation> = resp.json().await?;
    Ok(violations)
}

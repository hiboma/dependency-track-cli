use anyhow::Result;

use crate::client::DtClient;
use crate::model::license::License;

#[allow(dead_code)]
pub async fn list(client: &DtClient) -> Result<Vec<License>> {
    let resp = client.get("/api/v1/license").await?;
    let licenses: Vec<License> = resp.json().await?;
    Ok(licenses)
}

pub async fn get(client: &DtClient, license_id: &str) -> Result<License> {
    let resp = client.get(&format!("/api/v1/license/{license_id}")).await?;
    let license: License = resp.json().await?;
    Ok(license)
}

#[allow(dead_code)]
pub async fn list_concise(client: &DtClient) -> Result<Vec<License>> {
    let resp = client.get("/api/v1/license/concise").await?;
    let licenses: Vec<License> = resp.json().await?;
    Ok(licenses)
}

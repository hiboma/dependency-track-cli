use anyhow::Result;

use crate::client::DtClient;
use crate::model::bom::BomUploadResponse;
use crate::model::project::{CloneProjectRequest, CreateProjectRequest, Project};

#[allow(dead_code)]
pub async fn list(client: &DtClient) -> Result<Vec<Project>> {
    let resp = client.get("/api/v1/project").await?;
    let projects: Vec<Project> = resp.json().await?;
    Ok(projects)
}

pub async fn get(client: &DtClient, uuid: &str) -> Result<Project> {
    let resp = client.get(&format!("/api/v1/project/{uuid}")).await?;
    let project: Project = resp.json().await?;
    Ok(project)
}

pub async fn create(client: &DtClient, req: &CreateProjectRequest) -> Result<Project> {
    let resp = client.put("/api/v1/project", req).await?;
    let project: Project = resp.json().await?;
    Ok(project)
}

pub async fn delete(client: &DtClient, uuid: &str) -> Result<()> {
    client.delete(&format!("/api/v1/project/{uuid}")).await?;
    Ok(())
}

pub async fn batch_delete(client: &DtClient, uuids: &[String]) -> Result<()> {
    client.post("/api/v1/project/batchDelete", &uuids).await?;
    Ok(())
}

pub async fn lookup(client: &DtClient, name: &str, version: &str) -> Result<Project> {
    let resp = client
        .get_with_query(
            "/api/v1/project/lookup",
            &[("name", name), ("version", version)],
        )
        .await?;
    let project: Project = resp.json().await?;
    Ok(project)
}

pub async fn update(client: &DtClient, project: &Project) -> Result<Project> {
    let resp = client.post("/api/v1/project", project).await?;
    let updated: Project = resp.json().await?;
    Ok(updated)
}

pub async fn clone(client: &DtClient, req: &CloneProjectRequest) -> Result<BomUploadResponse> {
    let resp = client.put("/api/v1/project/clone", req).await?;
    let token: BomUploadResponse = resp.json().await?;
    Ok(token)
}

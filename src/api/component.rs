use anyhow::Result;
use std::collections::HashMap;

use crate::client::DtClient;
use crate::model::component::Component;

#[allow(dead_code)]
pub async fn list_by_project(client: &DtClient, project_uuid: &str) -> Result<Vec<Component>> {
    let resp = client
        .get(&format!("/api/v1/component/project/{project_uuid}"))
        .await?;
    let components: Vec<Component> = resp.json().await?;
    Ok(components)
}

pub async fn get(
    client: &DtClient,
    uuid: &str,
    include_repository_meta_data: bool,
) -> Result<Component> {
    let path = format!("/api/v1/component/{uuid}");
    let resp = if include_repository_meta_data {
        client
            .get_with_query(&path, &[("includeRepositoryMetaData", "true")])
            .await?
    } else {
        client.get(&path).await?
    };
    let component: Component = resp.json().await?;
    Ok(component)
}

/// Search result from /v1/search/component
#[derive(Debug, serde::Deserialize, serde::Serialize)]
pub struct SearchResult {
    #[serde(default)]
    pub results: HashMap<String, Vec<Component>>,
}

pub async fn search(client: &DtClient, query: &str) -> Result<SearchResult> {
    let resp = client
        .get_with_query("/api/v1/search/component", &[("query", query)])
        .await?;
    let result: SearchResult = resp.json().await?;
    Ok(result)
}

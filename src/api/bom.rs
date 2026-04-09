use anyhow::{Context, Result};
use base64::Engine;

use crate::client::DtClient;
use crate::model::bom::{BomSubmitRequest, BomUploadResponse, IsTokenBeingProcessedResponse};

pub struct BomUploadOptions {
    pub project_uuid: String,
    pub bom_path: String,
    pub auto_create: bool,
    pub project_name: Option<String>,
    pub project_version: Option<String>,
    pub parent_name: Option<String>,
    pub parent_version: Option<String>,
    pub parent_uuid: Option<String>,
    pub is_latest: Option<bool>,
}

pub async fn upload(client: &DtClient, opts: &BomUploadOptions) -> Result<BomUploadResponse> {
    let bom_bytes = std::fs::read(&opts.bom_path)
        .with_context(|| format!("Failed to read BOM file: {}", opts.bom_path))?;
    let bom_base64 = base64::engine::general_purpose::STANDARD.encode(&bom_bytes);

    let req = BomSubmitRequest {
        project: opts.project_uuid.clone(),
        auto_create: opts.auto_create,
        project_name: opts.project_name.clone(),
        project_version: opts.project_version.clone(),
        parent_name: opts.parent_name.clone(),
        parent_version: opts.parent_version.clone(),
        parent_uuid: opts.parent_uuid.clone(),
        is_latest: opts.is_latest,
        bom: bom_base64,
    };

    let resp = client.put("/api/v1/bom", &req).await?;
    let upload_resp: BomUploadResponse = resp.json().await?;
    Ok(upload_resp)
}

pub struct BomExportOptions {
    pub project_uuid: String,
    pub format: String,
    pub variant: Option<String>,
    pub download: bool,
    pub spec_version: Option<String>,
}

pub async fn export(client: &DtClient, opts: &BomExportOptions) -> Result<String> {
    let mut query: Vec<(&str, &str)> = vec![("format", &opts.format)];
    if let Some(ref variant) = opts.variant {
        query.push(("variant", variant));
    }
    if opts.download {
        query.push(("download", "true"));
    }
    if let Some(ref version) = opts.spec_version {
        query.push(("version", version));
    }
    let resp = client
        .get_with_query(
            &format!("/api/v1/bom/cyclonedx/project/{}", opts.project_uuid),
            &query,
        )
        .await?;
    let body = resp.text().await?;
    Ok(body)
}

pub async fn token_status(client: &DtClient, token: &str) -> Result<bool> {
    let resp = client.get(&format!("/api/v1/bom/token/{token}")).await?;
    let status: IsTokenBeingProcessedResponse = resp.json().await?;
    Ok(status.processing)
}

use anyhow::Result;

use crate::client::DtClient;
use crate::model::version::About;

pub async fn get(client: &DtClient) -> Result<About> {
    let resp = client.get("/api/version").await?;
    let about: About = resp.json().await?;
    Ok(about)
}

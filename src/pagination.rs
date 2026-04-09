use anyhow::Result;
use reqwest::Response;
use serde::de::DeserializeOwned;

use crate::client::DtClient;

#[derive(Debug, Clone)]
pub struct PageParams {
    pub page_size: u32,
    pub page: Option<u32>,
    pub all: bool,
    pub progress: bool,
    pub sort_name: Option<String>,
    pub sort_order: Option<String>,
    /// Additional query parameters to include in each request
    pub extra_query: Vec<(String, String)>,
}

impl Default for PageParams {
    fn default() -> Self {
        PageParams {
            page_size: 100,
            page: None,
            all: false,
            progress: false,
            sort_name: None,
            sort_order: None,
            extra_query: Vec::new(),
        }
    }
}

/// Fetch a single page with pagination query parameters
async fn fetch_page(
    client: &DtClient,
    path: &str,
    page_number: u32,
    params: &PageParams,
) -> Result<Response> {
    let mut query: Vec<(&str, String)> = vec![
        ("pageNumber", page_number.to_string()),
        ("pageSize", params.page_size.to_string()),
    ];
    if let Some(ref sort_name) = params.sort_name {
        query.push(("sortName", sort_name.clone()));
    }
    if let Some(ref sort_order) = params.sort_order {
        query.push(("sortOrder", sort_order.clone()));
    }
    for (key, value) in &params.extra_query {
        query.push((key, value.clone()));
    }
    client.get_with_query(path, &query).await
}

/// Fetch items with pagination support.
/// Returns total count from X-Total-Count header (if available) and collected items.
pub async fn fetch_paginated<T: DeserializeOwned>(
    client: &DtClient,
    path: &str,
    params: &PageParams,
) -> Result<Vec<T>> {
    if params.all {
        fetch_all_pages(client, path, params).await
    } else {
        let page = params.page.unwrap_or(1);
        let resp = fetch_page(client, path, page, params).await?;
        let items: Vec<T> = resp.json().await?;
        Ok(items)
    }
}

async fn fetch_all_pages<T: DeserializeOwned>(
    client: &DtClient,
    path: &str,
    params: &PageParams,
) -> Result<Vec<T>> {
    let mut all_items: Vec<T> = Vec::new();
    let mut page_number: u32 = 1;

    loop {
        let resp = fetch_page(client, path, page_number, params).await?;

        let total_count = resp
            .headers()
            .get("X-Total-Count")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.parse::<u64>().ok());

        let items: Vec<T> = resp.json().await?;
        let count = items.len();
        all_items.extend(items);

        if params.progress {
            if let Some(total) = total_count {
                eprintln!(
                    "Fetched page {} ({}/{} items)",
                    page_number,
                    all_items.len(),
                    total
                );
            } else {
                eprintln!(
                    "Fetched page {} ({} items so far)",
                    page_number,
                    all_items.len()
                );
            }
        }

        // If we got fewer items than page_size, we've reached the last page
        if (count as u32) < params.page_size {
            break;
        }

        // Safety: also stop if total_count is known and we've fetched enough
        if let Some(total) = total_count
            && all_items.len() as u64 >= total
        {
            break;
        }

        page_number += 1;
    }

    Ok(all_items)
}

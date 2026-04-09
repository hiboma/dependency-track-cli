use anyhow::Result;
use clap::Subcommand;

use crate::api;
use crate::client::DtClient;
use crate::model::component::{Component, ComponentRow};
use crate::output::{self, OutputFormat};
use crate::pagination::{self, PageParams};

#[derive(Debug, Subcommand)]
pub enum ComponentCommand {
    /// List components for a project
    List {
        /// Project UUID
        #[arg(long)]
        project: String,
        /// Number of items per page
        #[arg(long, default_value = "100")]
        page_size: u32,
        /// Page number (1-based)
        #[arg(long)]
        page: Option<u32>,
        /// Fetch all pages automatically
        #[arg(long)]
        all: bool,
        /// Show pagination progress on stderr
        #[arg(long)]
        progress: bool,
        /// Only return direct dependencies (exclude transitive)
        #[arg(long)]
        only_direct: bool,
        /// Only return outdated components
        #[arg(long)]
        only_outdated: bool,
    },
    /// Get component details by UUID
    Get {
        /// Component UUID
        uuid: String,
        /// Include third-party repository metadata
        #[arg(long)]
        include_repository_meta_data: bool,
    },
    /// Search components across all projects
    Search {
        /// Search query string
        #[arg(long)]
        query: String,
    },
}

pub async fn run(client: &DtClient, cmd: ComponentCommand, format: OutputFormat) -> Result<()> {
    match cmd {
        ComponentCommand::List {
            project,
            page_size,
            page,
            all,
            progress,
            only_direct,
            only_outdated,
        } => {
            let mut extra_query = Vec::new();
            if only_direct {
                extra_query.push(("onlyDirect".to_string(), "true".to_string()));
            }
            if only_outdated {
                extra_query.push(("onlyOutdated".to_string(), "true".to_string()));
            }
            let params = PageParams {
                page_size,
                page,
                all,
                progress,
                extra_query,
                ..Default::default()
            };
            let components: Vec<Component> = pagination::fetch_paginated(
                client,
                &format!("/api/v1/component/project/{project}"),
                &params,
            )
            .await?;
            match format {
                OutputFormat::Table => {
                    let rows: Vec<ComponentRow> =
                        components.iter().map(ComponentRow::from).collect();
                    output::print_table(&rows);
                }
                OutputFormat::Json => output::print_json(&components)?,
            }
        }
        ComponentCommand::Get {
            uuid,
            include_repository_meta_data,
        } => {
            let component =
                api::component::get(client, &uuid, include_repository_meta_data).await?;
            match format {
                OutputFormat::Table => {
                    let row = ComponentRow::from(&component);
                    output::print_single_table(&row);
                }
                OutputFormat::Json => output::print_json(&component)?,
            }
        }
        ComponentCommand::Search { query } => {
            let result = api::component::search(client, &query).await?;
            match format {
                OutputFormat::Table => {
                    let components: Vec<&Component> = result.results.values().flatten().collect();
                    let rows: Vec<ComponentRow> =
                        components.iter().map(|c| ComponentRow::from(*c)).collect();
                    output::print_table(&rows);
                }
                OutputFormat::Json => output::print_json(&result)?,
            }
        }
    }
    Ok(())
}

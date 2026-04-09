use anyhow::Result;
use clap::Subcommand;

use crate::api;
use crate::client::DtClient;
use crate::model::license::{License, LicenseRow};
use crate::output::{self, OutputFormat};
use crate::pagination::{self, PageParams};

#[derive(Debug, Subcommand)]
pub enum LicenseCommand {
    /// List all licenses
    List {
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
        /// Use concise listing (less metadata)
        #[arg(long)]
        concise: bool,
    },
    /// Get a license by its SPDX ID
    Get {
        /// License SPDX ID (e.g. MIT, Apache-2.0)
        license_id: String,
    },
}

pub async fn run(client: &DtClient, cmd: LicenseCommand, format: OutputFormat) -> Result<()> {
    match cmd {
        LicenseCommand::List {
            page_size,
            page,
            all,
            progress,
            concise,
        } => {
            let params = PageParams {
                page_size,
                page,
                all,
                progress,
                ..Default::default()
            };
            let path = if concise {
                "/api/v1/license/concise"
            } else {
                "/api/v1/license"
            };
            let licenses: Vec<License> = pagination::fetch_paginated(client, path, &params).await?;
            match format {
                OutputFormat::Table => {
                    let rows: Vec<LicenseRow> = licenses.iter().map(LicenseRow::from).collect();
                    output::print_table(&rows);
                }
                OutputFormat::Json => output::print_json(&licenses)?,
            }
        }
        LicenseCommand::Get { license_id } => {
            let license = api::license::get(client, &license_id).await?;
            match format {
                OutputFormat::Table => {
                    let row = LicenseRow::from(&license);
                    output::print_single_table(&row);
                }
                OutputFormat::Json => output::print_json(&license)?,
            }
        }
    }
    Ok(())
}

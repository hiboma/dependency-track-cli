use anyhow::Result;
use clap::Subcommand;

use crate::client::DtClient;
use crate::model::violation::{PolicyViolation, PolicyViolationRow};
use crate::output::{self, OutputFormat};
use crate::pagination::{self, PageParams};

#[derive(Debug, Subcommand)]
pub enum ViolationCommand {
    /// List policy violations for a project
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
        /// Include suppressed violations
        #[arg(long)]
        suppressed: bool,
    },
}

pub async fn run(client: &DtClient, cmd: ViolationCommand, format: OutputFormat) -> Result<()> {
    match cmd {
        ViolationCommand::List {
            project,
            page_size,
            page,
            all,
            progress,
            suppressed,
        } => {
            let mut extra_query = Vec::new();
            if suppressed {
                extra_query.push(("suppressed".to_string(), "true".to_string()));
            }
            let params = PageParams {
                page_size,
                page,
                all,
                progress,
                extra_query,
                ..Default::default()
            };
            let path = format!("/api/v1/violation/project/{project}");
            let violations: Vec<PolicyViolation> =
                pagination::fetch_paginated(client, &path, &params).await?;
            match format {
                OutputFormat::Table => {
                    let rows: Vec<PolicyViolationRow> =
                        violations.iter().map(PolicyViolationRow::from).collect();
                    output::print_table(&rows);
                }
                OutputFormat::Json => output::print_json(&violations)?,
            }
        }
    }
    Ok(())
}

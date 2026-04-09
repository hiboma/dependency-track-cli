use anyhow::Result;
use clap::Subcommand;

use crate::api;
use crate::client::DtClient;
use crate::model::finding::{Finding, FindingRow};
use crate::output::{self, OutputFormat};
use crate::pagination::{self, PageParams};

#[derive(Debug, Subcommand)]
pub enum FindingCommand {
    /// List findings for a project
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
        /// Include suppressed findings
        #[arg(long)]
        suppressed: bool,
        /// Filter by vulnerability source (e.g. NVD, GITHUB, OSV, SNYK, TRIVY)
        #[arg(long)]
        source: Option<String>,
    },
    /// Trigger vulnerability analysis on a project
    Analyze {
        /// Project UUID
        #[arg(long)]
        project: String,
    },
    /// Export findings for a project (FPF format)
    Export {
        /// Project UUID
        #[arg(long)]
        project: String,
    },
}

pub async fn run(client: &DtClient, cmd: FindingCommand, format: OutputFormat) -> Result<()> {
    match cmd {
        FindingCommand::List {
            project,
            page_size,
            page,
            all,
            progress,
            suppressed,
            source,
        } => {
            let mut extra_query = Vec::new();
            if suppressed {
                extra_query.push(("suppressed".to_string(), "true".to_string()));
            }
            if let Some(ref src) = source {
                extra_query.push(("source".to_string(), src.clone()));
            }
            let params = PageParams {
                page_size,
                page,
                all,
                progress,
                extra_query,
                ..Default::default()
            };
            let findings: Vec<Finding> = pagination::fetch_paginated(
                client,
                &format!("/api/v1/finding/project/{project}"),
                &params,
            )
            .await?;
            match format {
                OutputFormat::Table => {
                    let rows: Vec<FindingRow> = findings.iter().map(FindingRow::from).collect();
                    output::print_table(&rows);
                }
                OutputFormat::Json => output::print_json(&findings)?,
            }
        }
        FindingCommand::Analyze { project } => {
            let resp = api::finding::analyze_project(client, &project).await?;
            match format {
                OutputFormat::Table => {
                    println!("Vulnerability analysis triggered. Token: {}", resp.token);
                }
                OutputFormat::Json => output::print_json(&resp)?,
            }
        }
        FindingCommand::Export { project } => {
            let body = api::finding::export_project(client, &project).await?;
            println!("{body}");
        }
    }
    Ok(())
}

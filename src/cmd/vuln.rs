use anyhow::Result;
use clap::Subcommand;

use crate::api;
use crate::client::DtClient;
use crate::model::vulnerability::{Vulnerability, VulnerabilityRow};
use crate::output::{self, OutputFormat};
use crate::pagination::{self, PageParams};

#[derive(Debug, Subcommand)]
pub enum VulnCommand {
    /// List vulnerabilities for a project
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
        /// Include suppressed vulnerabilities
        #[arg(long)]
        suppressed: bool,
    },
    /// Get vulnerability details by UUID
    Get {
        /// Vulnerability UUID
        uuid: String,
    },
    /// Lookup a vulnerability by source and vulnerability ID (e.g. NVD + CVE-2024-1234)
    Lookup {
        /// Vulnerability source (e.g. NVD, GITHUB, OSV, SNYK)
        #[arg(long)]
        source: String,
        /// Vulnerability ID (e.g. CVE-2024-1234)
        #[arg(long)]
        vuln_id: String,
    },
}

pub async fn run(client: &DtClient, cmd: VulnCommand, format: OutputFormat) -> Result<()> {
    match cmd {
        VulnCommand::List {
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
            let vulns: Vec<Vulnerability> = pagination::fetch_paginated(
                client,
                &format!("/api/v1/vulnerability/project/{project}"),
                &params,
            )
            .await?;
            match format {
                OutputFormat::Table => {
                    let rows: Vec<VulnerabilityRow> =
                        vulns.iter().map(VulnerabilityRow::from).collect();
                    output::print_table(&rows);
                }
                OutputFormat::Json => output::print_json(&vulns)?,
            }
        }
        VulnCommand::Get { uuid } => {
            let vuln = api::vulnerability::get(client, &uuid).await?;
            match format {
                OutputFormat::Table => {
                    let row = VulnerabilityRow::from(&vuln);
                    output::print_single_table(&row);
                }
                OutputFormat::Json => output::print_json(&vuln)?,
            }
        }
        VulnCommand::Lookup { source, vuln_id } => {
            let vuln =
                api::vulnerability::get_by_source_and_vuln(client, &source, &vuln_id).await?;
            match format {
                OutputFormat::Table => {
                    let row = VulnerabilityRow::from(&vuln);
                    output::print_single_table(&row);
                }
                OutputFormat::Json => output::print_json(&vuln)?,
            }
        }
    }
    Ok(())
}

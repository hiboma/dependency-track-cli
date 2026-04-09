use anyhow::Result;
use clap::Subcommand;

use crate::api;
use crate::client::DtClient;
use crate::output::{self, OutputFormat};

#[derive(Debug, Subcommand)]
pub enum MetricsCommand {
    /// Get current metrics for a project
    Project {
        /// Project UUID
        uuid: String,
    },
    /// Get current portfolio metrics
    Portfolio,
}

pub async fn run(client: &DtClient, cmd: MetricsCommand, format: OutputFormat) -> Result<()> {
    match cmd {
        MetricsCommand::Project { uuid } => {
            let metrics = api::metrics::project_current(client, &uuid).await?;
            match format {
                OutputFormat::Table => {
                    let rows = metrics.to_rows();
                    output::print_table(&rows);
                }
                OutputFormat::Json => output::print_json(&metrics)?,
            }
        }
        MetricsCommand::Portfolio => {
            let metrics = api::metrics::portfolio_current(client).await?;
            match format {
                OutputFormat::Table => {
                    let rows = metrics.to_rows();
                    output::print_table(&rows);
                }
                OutputFormat::Json => output::print_json(&metrics)?,
            }
        }
    }
    Ok(())
}

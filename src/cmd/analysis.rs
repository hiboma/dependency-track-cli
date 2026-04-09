use anyhow::Result;
use clap::Subcommand;

use crate::api;
use crate::client::DtClient;
use crate::model::analysis::AnalysisRequest;
use crate::output::{self, OutputFormat};

#[derive(Debug, Subcommand)]
pub enum AnalysisCommand {
    /// Retrieve an analysis trail for a component vulnerability
    Get {
        /// Component UUID
        #[arg(long)]
        component: String,
        /// Vulnerability UUID
        #[arg(long)]
        vulnerability: String,
        /// Project UUID (optional)
        #[arg(long)]
        project: Option<String>,
    },
    /// Record an analysis decision
    Update {
        /// Component UUID
        #[arg(long)]
        component: String,
        /// Vulnerability UUID
        #[arg(long)]
        vulnerability: String,
        /// Project UUID (optional)
        #[arg(long)]
        project: Option<String>,
        /// Analysis state (EXPLOITABLE, IN_TRIAGE, FALSE_POSITIVE, NOT_AFFECTED, RESOLVED, NOT_SET)
        #[arg(long)]
        state: Option<String>,
        /// Analysis justification (CODE_NOT_PRESENT, CODE_NOT_REACHABLE, REQUIRES_CONFIGURATION, REQUIRES_DEPENDENCY, REQUIRES_ENVIRONMENT, PROTECTED_BY_COMPILER, PROTECTED_AT_RUNTIME, PROTECTED_AT_PERIMETER, PROTECTED_BY_MITIGATING_CONTROL, NOT_SET)
        #[arg(long)]
        justification: Option<String>,
        /// Analysis response (CAN_NOT_FIX, WILL_NOT_FIX, UPDATE, ROLLBACK, WORKAROUND_AVAILABLE, NOT_SET)
        #[arg(long)]
        response: Option<String>,
        /// Analysis details
        #[arg(long)]
        details: Option<String>,
        /// Comment
        #[arg(long)]
        comment: Option<String>,
        /// Mark as suppressed
        #[arg(long)]
        suppressed: Option<bool>,
    },
}

pub async fn run(client: &DtClient, cmd: AnalysisCommand, format: OutputFormat) -> Result<()> {
    match cmd {
        AnalysisCommand::Get {
            component,
            vulnerability,
            project,
        } => {
            let analysis =
                api::analysis::get(client, &component, &vulnerability, project.as_deref()).await?;
            match format {
                OutputFormat::Table => {
                    let rows = analysis.to_rows();
                    output::print_table(&rows);
                }
                OutputFormat::Json => output::print_json(&analysis)?,
            }
        }
        AnalysisCommand::Update {
            component,
            vulnerability,
            project,
            state,
            justification,
            response,
            details,
            comment,
            suppressed,
        } => {
            let req = AnalysisRequest {
                project,
                component,
                vulnerability,
                analysis_state: state,
                analysis_justification: justification,
                analysis_response: response,
                analysis_details: details,
                comment,
                suppressed,
            };
            let analysis = api::analysis::update(client, &req).await?;
            match format {
                OutputFormat::Table => {
                    let rows = analysis.to_rows();
                    output::print_table(&rows);
                }
                OutputFormat::Json => output::print_json(&analysis)?,
            }
            println!("Analysis updated successfully.");
        }
    }
    Ok(())
}

use anyhow::Result;
use clap::Subcommand;

use crate::api;
use crate::client::DtClient;

#[derive(Debug, Subcommand)]
pub enum BomCommand {
    /// Upload a BOM file to a project
    Upload {
        /// Project UUID
        #[arg(long)]
        project: String,
        /// Path to BOM file (CycloneDX JSON or XML)
        #[arg(long)]
        file: String,
        /// Auto-create the project if it does not exist
        #[arg(long)]
        auto_create: bool,
        /// Project name (used with --auto-create)
        #[arg(long)]
        project_name: Option<String>,
        /// Project version (used with --auto-create)
        #[arg(long)]
        project_version: Option<String>,
        /// Parent project name
        #[arg(long)]
        parent_name: Option<String>,
        /// Parent project version
        #[arg(long)]
        parent_version: Option<String>,
        /// Parent project UUID
        #[arg(long)]
        parent_uuid: Option<String>,
        /// Mark as latest version of the project
        #[arg(long)]
        is_latest: bool,
    },
    /// Export a project's BOM in CycloneDX format
    Export {
        /// Project UUID
        #[arg(long)]
        project: String,
        /// Output file path (prints to stdout if not specified)
        #[arg(long, short)]
        output: Option<String>,
        /// Output format (JSON or XML, default: JSON)
        #[arg(long, default_value = "JSON")]
        format: String,
        /// CycloneDX variant (inventory or withVulnerabilities)
        #[arg(long)]
        variant: Option<String>,
        /// Force download as attachment
        #[arg(long)]
        download: bool,
        /// CycloneDX spec version (default: 1.5)
        #[arg(long)]
        spec_version: Option<String>,
    },
}

pub async fn run(client: &DtClient, cmd: BomCommand) -> Result<()> {
    match cmd {
        BomCommand::Upload {
            project,
            file,
            auto_create,
            project_name,
            project_version,
            parent_name,
            parent_version,
            parent_uuid,
            is_latest,
        } => {
            let opts = api::bom::BomUploadOptions {
                project_uuid: project,
                bom_path: file,
                auto_create,
                project_name,
                project_version,
                parent_name,
                parent_version,
                parent_uuid,
                is_latest: if is_latest { Some(true) } else { None },
            };
            let resp = api::bom::upload(client, &opts).await?;
            println!("BOM uploaded successfully. Token: {}", resp.token);

            // Poll for processing status
            loop {
                tokio::time::sleep(std::time::Duration::from_secs(2)).await;
                let processing = api::bom::token_status(client, &resp.token).await?;
                if !processing {
                    println!("BOM processing completed.");
                    break;
                }
                println!("BOM is still being processed...");
            }
        }
        BomCommand::Export {
            project,
            output,
            format,
            variant,
            download,
            spec_version,
        } => {
            let opts = api::bom::BomExportOptions {
                project_uuid: project,
                format,
                variant,
                download,
                spec_version,
            };
            let bom = api::bom::export(client, &opts).await?;
            match output {
                Some(path) => {
                    std::fs::write(&path, &bom)?;
                    println!("BOM exported to {path}");
                }
                None => {
                    println!("{bom}");
                }
            }
        }
    }
    Ok(())
}

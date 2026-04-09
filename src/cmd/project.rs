use anyhow::Result;
use clap::Subcommand;

use crate::api;
use crate::client::DtClient;
use crate::model::project::Tag;
use crate::model::project::{
    CloneProjectRequest, CreateProjectRequest, ParentRef, Project, ProjectRow,
};
use crate::output::{self, OutputFormat};
use crate::pagination::{self, PageParams};

#[derive(Debug, Subcommand)]
pub enum ProjectCommand {
    /// List all projects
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
        /// Sort by field name (e.g. name, version, lastBomImport)
        #[arg(long)]
        sort_name: Option<String>,
        /// Sort order (asc or desc)
        #[arg(long)]
        sort_order: Option<String>,
        /// Filter by project name
        #[arg(long)]
        name: Option<String>,
        /// Exclude inactive projects
        #[arg(long)]
        exclude_inactive: bool,
        /// Only return root projects (exclude children)
        #[arg(long)]
        only_root: bool,
        /// Exclude projects assigned to the team with this UUID
        #[arg(long)]
        not_assigned_to_team: Option<String>,
    },
    /// Get a project by UUID
    Get {
        /// Project UUID
        uuid: String,
    },
    /// Create a new project
    Create {
        /// Project name
        #[arg(long)]
        name: String,
        /// Project version
        #[arg(long)]
        version: Option<String>,
        /// Project description
        #[arg(long)]
        description: Option<String>,
        /// Project classifier (APPLICATION, LIBRARY, FRAMEWORK, etc.)
        #[arg(long, default_value = "APPLICATION")]
        classifier: String,
        /// Parent project UUID
        #[arg(long)]
        parent: Option<String>,
        /// Tags (comma-separated, e.g. "web,production")
        #[arg(long, value_delimiter = ',')]
        tags: Option<Vec<String>>,
    },
    /// Delete a project
    Delete {
        /// Project UUID
        uuid: String,
    },
    /// Batch delete projects by UUIDs
    BatchDelete {
        /// Project UUIDs (comma-separated or multiple arguments)
        #[arg(required = true, value_delimiter = ',')]
        uuids: Vec<String>,
    },
    /// Lookup a project by name and version
    Lookup {
        /// Project name
        #[arg(long)]
        name: String,
        /// Project version
        #[arg(long)]
        version: String,
    },
    /// Update a project (set active/inactive)
    Update {
        /// Project UUID
        #[arg(long)]
        uuid: String,
        /// Set project active status
        #[arg(long)]
        active: Option<bool>,
    },
    /// Clone a project
    Clone {
        /// Source project UUID
        #[arg(long)]
        project: String,
        /// Version for the cloned project
        #[arg(long)]
        version: String,
        /// Include tags
        #[arg(long)]
        include_tags: bool,
        /// Include properties
        #[arg(long)]
        include_properties: bool,
        /// Include dependencies
        #[arg(long)]
        include_dependencies: bool,
        /// Include components
        #[arg(long)]
        include_components: bool,
        /// Include services
        #[arg(long)]
        include_services: bool,
        /// Include audit history
        #[arg(long)]
        include_audit_history: bool,
        /// Include ACL
        #[arg(long)]
        include_acl: bool,
        /// Include policy violations
        #[arg(long)]
        include_policy_violations: bool,
        /// Make cloned project the latest version
        #[arg(long)]
        make_clone_latest: bool,
    },
}

pub async fn run(client: &DtClient, cmd: ProjectCommand, format: OutputFormat) -> Result<()> {
    match cmd {
        ProjectCommand::List {
            page_size,
            page,
            all,
            progress,
            sort_name,
            sort_order,
            name,
            exclude_inactive,
            only_root,
            not_assigned_to_team,
        } => {
            let mut extra_query = Vec::new();
            if let Some(ref n) = name {
                extra_query.push(("name".to_string(), n.clone()));
            }
            if exclude_inactive {
                extra_query.push(("excludeInactive".to_string(), "true".to_string()));
            }
            if only_root {
                extra_query.push(("onlyRoot".to_string(), "true".to_string()));
            }
            if let Some(ref team_uuid) = not_assigned_to_team {
                extra_query.push(("notAssignedToTeamWithUuid".to_string(), team_uuid.clone()));
            }
            let params = PageParams {
                page_size,
                page,
                all,
                progress,
                sort_name,
                sort_order,
                extra_query,
            };
            let projects: Vec<Project> =
                pagination::fetch_paginated(client, "/api/v1/project", &params).await?;
            match format {
                OutputFormat::Table => {
                    let rows: Vec<ProjectRow> = projects.iter().map(ProjectRow::from).collect();
                    output::print_table(&rows);
                }
                OutputFormat::Json => output::print_json(&projects)?,
            }
        }
        ProjectCommand::Get { uuid } => {
            let project = api::project::get(client, &uuid).await?;
            match format {
                OutputFormat::Table => {
                    let row = ProjectRow::from(&project);
                    output::print_single_table(&row);
                }
                OutputFormat::Json => output::print_json(&project)?,
            }
        }
        ProjectCommand::Create {
            name,
            version,
            description,
            classifier,
            parent,
            tags,
        } => {
            let req = CreateProjectRequest {
                name,
                version,
                description,
                classifier: Some(classifier),
                active: true,
                parent: parent.map(|uuid| ParentRef { uuid }),
                tags: tags.map(|t| t.into_iter().map(|name| Tag { name }).collect()),
            };
            let project = api::project::create(client, &req).await?;
            match format {
                OutputFormat::Table => {
                    let row = ProjectRow::from(&project);
                    output::print_single_table(&row);
                }
                OutputFormat::Json => output::print_json(&project)?,
            }
            println!("Project created successfully.");
        }
        ProjectCommand::Delete { uuid } => {
            api::project::delete(client, &uuid).await?;
            println!("Project {uuid} deleted successfully.");
        }
        ProjectCommand::BatchDelete { uuids } => {
            let count = uuids.len();
            api::project::batch_delete(client, &uuids).await?;
            println!("{count} projects deleted successfully.");
        }
        ProjectCommand::Lookup { name, version } => {
            let project = api::project::lookup(client, &name, &version).await?;
            match format {
                OutputFormat::Table => {
                    let row = ProjectRow::from(&project);
                    output::print_single_table(&row);
                }
                OutputFormat::Json => output::print_json(&project)?,
            }
        }
        ProjectCommand::Update { uuid, active } => {
            let mut project = api::project::get(client, &uuid).await?;
            if let Some(active) = active {
                project.active = Some(active);
            }
            // lastBomImport は Date 型で送信するとサーバがエラーになるため除外
            project.last_bom_import = None;
            project.last_bom_import_format = None;
            let updated = api::project::update(client, &project).await?;
            match format {
                OutputFormat::Table => {
                    let row = ProjectRow::from(&updated);
                    output::print_single_table(&row);
                }
                OutputFormat::Json => output::print_json(&updated)?,
            }
            println!("Project updated successfully.");
        }
        ProjectCommand::Clone {
            project,
            version,
            include_tags,
            include_properties,
            include_dependencies,
            include_components,
            include_services,
            include_audit_history,
            include_acl,
            include_policy_violations,
            make_clone_latest,
        } => {
            let req = CloneProjectRequest {
                project,
                version,
                include_tags: Some(include_tags),
                include_properties: Some(include_properties),
                include_dependencies: Some(include_dependencies),
                include_components: Some(include_components),
                include_services: Some(include_services),
                include_audit_history: Some(include_audit_history),
                include_acl: Some(include_acl),
                include_policy_violations: Some(include_policy_violations),
                make_clone_latest: Some(make_clone_latest),
            };
            let resp = api::project::clone(client, &req).await?;
            match format {
                OutputFormat::Table => {
                    println!("Project clone initiated. Token: {}", resp.token);
                }
                OutputFormat::Json => output::print_json(&resp)?,
            }
        }
    }
    Ok(())
}

mod api;
mod client;
mod cmd;
mod config;
mod model;
mod output;
mod pagination;

use anyhow::Result;
use clap::{CommandFactory, Parser, Subcommand};
use clap_complete::{Shell, generate};
use output::OutputFormat;

#[derive(Debug, Parser)]
#[command(name = "dt", about = "CLI for OWASP Dependency-Track", version)]
struct Cli {
    /// Base URL of the Dependency-Track instance (e.g. https://dtrack.example.com)
    #[arg(long, env = "DT_BASE_URL", global = true)]
    base_url: Option<String>,

    /// API key for authentication (env var or config file only -- not exposed as CLI argument)
    #[arg(skip)]
    api_key: Option<String>,

    /// Output format
    #[arg(long, short, default_value = "table", global = true)]
    output: OutputFormat,

    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Login with username/password to get a JWT token.
    /// Reads from DT_USERNAME / DT_PASSWORD env vars, or prompts interactively.
    Login,

    /// Show server version information
    Version,

    /// Manage projects
    #[command(subcommand)]
    Project(cmd::project::ProjectCommand),

    /// Upload and export BOMs
    #[command(subcommand)]
    Bom(cmd::bom::BomCommand),

    /// Query vulnerabilities
    #[command(subcommand)]
    Vuln(cmd::vuln::VulnCommand),

    /// List security findings
    #[command(subcommand)]
    Finding(cmd::finding::FindingCommand),

    /// Manage components
    #[command(subcommand)]
    Component(cmd::component::ComponentCommand),

    /// View metrics
    #[command(subcommand)]
    Metrics(cmd::metrics::MetricsCommand),

    /// View policy violations
    #[command(subcommand)]
    Violation(cmd::violation::ViolationCommand),

    /// Manage vulnerability analysis
    #[command(subcommand)]
    Analysis(cmd::analysis::AnalysisCommand),

    /// View licenses
    #[command(subcommand)]
    License(cmd::license::LicenseCommand),

    /// Generate shell completion script
    Completion {
        /// Target shell (bash, zsh, fish, powershell, elvish)
        shell: Shell,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    // Completion command does not need any configuration or auth
    if let Command::Completion { shell } = cli.command {
        let mut cmd = Cli::command();
        let bin_name = cmd.get_name().to_string();
        generate(shell, &mut cmd, bin_name, &mut std::io::stdout());
        return Ok(());
    }

    // Login command only needs base_url, not auth
    if let Command::Login = cli.command {
        let base_url = config::Config::load_base_url_only(cli.base_url.as_deref())?;
        let username = std::env::var("DT_USERNAME")
            .ok()
            .filter(|s| !s.is_empty())
            .map_or_else(|| cmd::login::prompt("Username: "), Ok)?;
        let password = std::env::var("DT_PASSWORD")
            .ok()
            .filter(|s| !s.is_empty())
            .map_or_else(|| cmd::login::prompt_password("Password: "), Ok)?;
        return cmd::login::run(&base_url, &username, &password).await;
    }

    let config = config::Config::load(cli.base_url.as_deref(), cli.api_key.as_deref())?;
    let client = client::DtClient::new(&config)?;

    match cli.command {
        Command::Login | Command::Completion { .. } => unreachable!(),
        Command::Version => {
            let about = api::version::get(&client).await?;
            match cli.output {
                OutputFormat::Table => {
                    let rows = about.to_rows();
                    output::print_table(&rows);
                }
                OutputFormat::Json => output::print_json(&about)?,
            }
            Ok(())
        }
        Command::Project(cmd) => cmd::project::run(&client, cmd, cli.output).await,
        Command::Bom(cmd) => cmd::bom::run(&client, cmd).await,
        Command::Vuln(cmd) => cmd::vuln::run(&client, cmd, cli.output).await,
        Command::Finding(cmd) => cmd::finding::run(&client, cmd, cli.output).await,
        Command::Component(cmd) => cmd::component::run(&client, cmd, cli.output).await,
        Command::Metrics(cmd) => cmd::metrics::run(&client, cmd, cli.output).await,
        Command::Violation(cmd) => cmd::violation::run(&client, cmd, cli.output).await,
        Command::Analysis(cmd) => cmd::analysis::run(&client, cmd, cli.output).await,
        Command::License(cmd) => cmd::license::run(&client, cmd, cli.output).await,
    }
}

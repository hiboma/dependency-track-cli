# dt -- Dependency-Track CLI

A command-line interface for the [OWASP Dependency-Track](https://dependencytrack.org/) REST API (v4.14.0), written in Rust.

## Installation

```bash
cargo install --path .
```

## Shell completion

`dt` can generate shell completion scripts via `dt completion <shell>`.
Supported shells: `bash`, `zsh`, `fish`, `powershell`, `elvish`.

### zsh

Write the completion script to a directory on your `$fpath` and reload `compinit`.

```bash
mkdir -p ~/.zsh/completions
dt completion zsh > ~/.zsh/completions/_dt
```

Add the directory to `$fpath` in `~/.zshrc` before `compinit` is called.

```zsh
fpath=(~/.zsh/completions $fpath)
autoload -Uz compinit && compinit
```

### bash

Write the script to a user-owned completion directory so that no elevated
privileges are required.

```bash
mkdir -p "${XDG_DATA_HOME:-$HOME/.local/share}/bash-completion/completions"
dt completion bash > "${XDG_DATA_HOME:-$HOME/.local/share}/bash-completion/completions/dt"
```

### fish

```bash
dt completion fish > ~/.config/fish/completions/dt.fish
```

## Configuration

`dt` resolves the base URL in the following priority order:

1. `--base-url` CLI argument
2. `DT_BASE_URL` environment variable
3. `base_url` in config file

Config file location: `~/.config/dependency-track-cli/config.toml`

```toml
base_url = "https://dtrack.example.com"
api_key = "YOUR_API_KEY"
```

A `.env.sample` file is included in the repository as a template. Copy it to `.env` and fill in your values.

## Authentication

`dt` supports two authentication methods: API Key and JWT Token.

### API Key (recommended for automation)

API keys can be generated in the Dependency-Track web UI under Administration > Teams.

```bash
# Environment variable
export DT_API_KEY=YOUR_API_KEY
dt project list

# CLI argument
dt --api-key YOUR_API_KEY project list

# Config file (~/.config/dependency-track-cli/config.toml)
# api_key = "YOUR_API_KEY"
```

Priority order: `--api-key` flag > `DT_API_KEY` env var > config file.

### JWT Token (obtained via `dt login`)

The `login` command authenticates with username/password and prints a JWT token to stdout.

```bash
# Interactive prompt (recommended -- credentials do not appear in process list)
export DT_TOKEN=$(dt login)

# Environment variables (credentials do not appear in process list)
export DT_USERNAME=admin
export DT_PASSWORD=secret
export DT_TOKEN=$(dt login)

# CLI arguments (credentials visible in process list -- not recommended)
export DT_TOKEN=$(dt login -u admin -p secret)
```

When both `DT_API_KEY` and `DT_TOKEN` are set, `DT_API_KEY` takes precedence.

### Authentication priority

| Priority | Source | Header |
|----------|--------|--------|
| 1 | `--api-key` / `DT_API_KEY` / config file | `X-API-Key` |
| 2 | `DT_TOKEN` | `Authorization: Bearer` |

## Usage

### Output format

All commands support `--output table` (default) and `--output json`.

```bash
dt --output json project list
```

### Login

```bash
# Interactive prompt (password input is hidden)
dt login

# Via environment variables
DT_USERNAME=admin DT_PASSWORD=secret dt login
```

### Projects

```bash
# List all projects
dt project list

# Filter by name
dt project list --name my-app

# Exclude inactive projects
dt project list --exclude-inactive

# Only root projects (exclude children)
dt project list --only-root

# Exclude projects assigned to a specific team
dt project list --not-assigned-to-team <team-uuid>

# Get a project by UUID
dt project get <uuid>

# Create a project
dt project create --name my-app --version 1.0.0 --description "My application" --classifier APPLICATION

# Create a project with parent and tags
dt project create --name my-app --version 1.0.0 --parent <parent-uuid> --tags web,production

# Delete a project
dt project delete <uuid>

# Lookup a project by name and version
dt project lookup --name my-app --version 1.0.0
```

### BOM (Bill of Materials)

```bash
# Upload a CycloneDX BOM
dt bom upload --project <uuid> --file bom.json

# Upload with auto-create project
dt bom upload --project <uuid> --file bom.json --auto-create --project-name my-app --project-version 1.0.0

# Upload with parent project
dt bom upload --project <uuid> --file bom.json --parent-uuid <parent-uuid>

# Upload and mark as latest version
dt bom upload --project <uuid> --file bom.json --is-latest

# Export a BOM
dt bom export --project <uuid> -o bom.json

# Export as XML
dt bom export --project <uuid> --format XML -o bom.xml

# Export with vulnerabilities
dt bom export --project <uuid> --variant withVulnerabilities

# Export with specific CycloneDX spec version
dt bom export --project <uuid> --spec-version 1.6
```

### Vulnerabilities

```bash
# List vulnerabilities for a project
dt vuln list --project <uuid>

# Include suppressed vulnerabilities
dt vuln list --project <uuid> --suppressed

# Get vulnerability details
dt vuln get <uuid>

# Lookup a vulnerability by source and ID (e.g. CVE)
dt vuln lookup --source NVD --vuln-id CVE-2024-1234
```

### Findings

```bash
# List findings for a project
dt finding list --project <uuid>

# Include suppressed findings
dt finding list --project <uuid> --suppressed

# Filter by vulnerability source
dt finding list --project <uuid> --source NVD

# Trigger vulnerability analysis on a project
dt finding analyze --project <uuid>

# Export findings in FPF format
dt finding export --project <uuid>
```

### Components

```bash
# List components for a project
dt component list --project <uuid>

# Only direct dependencies (exclude transitive)
dt component list --project <uuid> --only-direct

# Only outdated components
dt component list --project <uuid> --only-outdated

# Get component details
dt component get <uuid>

# Get component with repository metadata
dt component get <uuid> --include-repository-meta-data

# Search components across all projects
dt component search --query log4j

# Search by group name
dt component search --query "org.apache.commons"

# Search by PURL
dt component search --query "pkg:npm/express"

# Wildcard search
dt component search --query "jackson*"
```

### Metrics

```bash
# Get project metrics
dt metrics project <uuid>

# Get portfolio metrics
dt metrics portfolio
```

### Policy Violations

```bash
# List policy violations for a project
dt violation list --project <uuid>

# Include suppressed violations
dt violation list --project <uuid> --suppressed
```

### Analysis

```bash
# Get analysis trail for a component vulnerability
dt analysis get --component <component-uuid> --vulnerability <vuln-uuid>

# Record an analysis decision
dt analysis update --component <component-uuid> --vulnerability <vuln-uuid> \
  --state FALSE_POSITIVE --justification CODE_NOT_REACHABLE --comment "Not affected"
```

### Licenses

```bash
# List all licenses
dt license list

# List licenses (concise)
dt license list --concise

# Get a license by SPDX ID
dt license get MIT
```

### Server Version

```bash
# Show server version information
dt version
```

### Project Clone

```bash
# Clone a project with components and dependencies
dt project clone --project <uuid> --version 2.0.0 \
  --include-components --include-dependencies --include-tags
```

## Supported API Endpoints

| Command | Method | Endpoint |
|---------|--------|----------|
| `dt version` | GET | `/api/version` |
| `dt login` | POST | `/api/v1/user/login` |
| `dt project list` | GET | `/api/v1/project` |
| `dt project get` | GET | `/api/v1/project/{uuid}` |
| `dt project create` | PUT | `/api/v1/project` |
| `dt project delete` | DELETE | `/api/v1/project/{uuid}` |
| `dt project batch-delete` | POST | `/api/v1/project/batchDelete` |
| `dt project lookup` | GET | `/api/v1/project/lookup` |
| `dt project clone` | PUT | `/api/v1/project/clone` |
| `dt bom upload` | PUT | `/api/v1/bom` |
| `dt bom export` | GET | `/api/v1/bom/cyclonedx/project/{uuid}` |
| `dt vuln list` | GET | `/api/v1/vulnerability/project/{uuid}` |
| `dt vuln get` | GET | `/api/v1/vulnerability/{uuid}` |
| `dt vuln lookup` | GET | `/api/v1/vulnerability/source/{source}/vuln/{vuln}` |
| `dt finding list` | GET | `/api/v1/finding/project/{uuid}` |
| `dt finding analyze` | POST | `/api/v1/finding/project/{uuid}/analyze` |
| `dt finding export` | GET | `/api/v1/finding/project/{uuid}/export` |
| `dt component list` | GET | `/api/v1/component/project/{uuid}` |
| `dt component get` | GET | `/api/v1/component/{uuid}` |
| `dt component search` | GET | `/api/v1/search/component` |
| `dt metrics project` | GET | `/api/v1/metrics/project/{uuid}/current` |
| `dt metrics portfolio` | GET | `/api/v1/metrics/portfolio/current` |
| `dt violation list` | GET | `/api/v1/violation/project/{uuid}` |
| `dt analysis get` | GET | `/api/v1/analysis` |
| `dt analysis update` | PUT | `/api/v1/analysis` |
| `dt license list` | GET | `/api/v1/license` |
| `dt license list --concise` | GET | `/api/v1/license/concise` |
| `dt license get` | GET | `/api/v1/license/{licenseId}` |

## License

Apache-2.0

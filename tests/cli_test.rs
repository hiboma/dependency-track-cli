use std::process::Command;

fn dt() -> Command {
    Command::new(env!("CARGO_BIN_EXE_dt"))
}

#[test]
fn test_help() {
    let output = dt().arg("--help").output().expect("Failed to run dt");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("CLI for OWASP Dependency-Track"));
    assert!(stdout.contains("project"));
    assert!(stdout.contains("bom"));
    assert!(stdout.contains("vuln"));
    assert!(stdout.contains("finding"));
    assert!(stdout.contains("component"));
    assert!(stdout.contains("metrics"));
}

#[test]
fn test_version() {
    let output = dt().arg("--version").output().expect("Failed to run dt");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("dt 0.1.0"));
}

#[test]
fn test_project_help() {
    let output = dt()
        .args(["project", "--help"])
        .output()
        .expect("Failed to run dt");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("list"));
    assert!(stdout.contains("get"));
    assert!(stdout.contains("create"));
    assert!(stdout.contains("delete"));
    assert!(stdout.contains("lookup"));
}

#[test]
fn test_bom_help() {
    let output = dt()
        .args(["bom", "--help"])
        .output()
        .expect("Failed to run dt");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("upload"));
    assert!(stdout.contains("export"));
}

#[test]
fn test_vuln_help() {
    let output = dt()
        .args(["vuln", "--help"])
        .output()
        .expect("Failed to run dt");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("list"));
    assert!(stdout.contains("get"));
}

#[test]
fn test_finding_help() {
    let output = dt()
        .args(["finding", "--help"])
        .output()
        .expect("Failed to run dt");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("list"));
}

#[test]
fn test_component_help() {
    let output = dt()
        .args(["component", "--help"])
        .output()
        .expect("Failed to run dt");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("list"));
    assert!(stdout.contains("get"));
}

#[test]
fn test_metrics_help() {
    let output = dt()
        .args(["metrics", "--help"])
        .output()
        .expect("Failed to run dt");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("project"));
    assert!(stdout.contains("portfolio"));
}

#[test]
fn test_no_args_shows_help() {
    let output = dt().output().expect("Failed to run dt");
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Usage:"));
}

#[test]
fn test_project_list_requires_config() {
    let output = dt()
        .args(["project", "list"])
        .env_remove("DT_BASE_URL")
        .env_remove("DT_API_KEY")
        .env_remove("DT_TOKEN")
        .env("XDG_CONFIG_HOME", "/nonexistent")
        .env("HOME", "/nonexistent")
        .output()
        .expect("Failed to run dt");
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("base_url is required"));
}

#[test]
fn test_output_json_flag_accepted() {
    let output = dt()
        .args(["--output", "json", "project", "--help"])
        .output()
        .expect("Failed to run dt");
    assert!(output.status.success());
}

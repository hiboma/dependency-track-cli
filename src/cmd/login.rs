use anyhow::{Context, Result};
use reqwest::Client;
use std::io::{self, BufRead, Write};

/// Prompt for a value on stderr (so stdout stays clean for token capture)
pub fn prompt(label: &str) -> Result<String> {
    eprint!("{label}");
    io::stderr().flush()?;
    let mut line = String::new();
    io::stdin().lock().read_line(&mut line)?;
    Ok(line.trim().to_string())
}

/// Prompt for a password on stderr with echo disabled
pub fn prompt_password(label: &str) -> Result<String> {
    eprint!("{label}");
    io::stderr().flush()?;
    let password = rpassword::read_password().context("Failed to read password")?;
    Ok(password)
}

pub async fn run(base_url: &str, username: &str, password: &str) -> Result<()> {
    let client = Client::new();
    let resp = client
        .post(format!("{base_url}/api/v1/user/login"))
        .header("Content-Type", "application/x-www-form-urlencoded")
        .body(format!(
            "username={}&password={}",
            urlencoded(username),
            urlencoded(password)
        ))
        .send()
        .await
        .context("Login request failed")?;

    let status = resp.status();
    let body = resp.text().await.unwrap_or_default();

    if status.is_success() {
        // Print token to stdout for use with: export DT_TOKEN=$(dt login ...)
        print!("{body}");
        Ok(())
    } else if status.as_u16() == 401 && body.contains("FORCE_PASSWORD_CHANGE") {
        anyhow::bail!("Password change required. Please change your password via the web UI first.")
    } else if status.as_u16() == 401 {
        anyhow::bail!("Login failed: invalid username or password.")
    } else {
        anyhow::bail!("Login failed: HTTP {status}")
    }
}

fn urlencoded(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            ' ' => "+".to_string(),
            c if c.is_ascii_alphanumeric() || "-._~".contains(c) => c.to_string(),
            c => format!("%{:02X}", c as u8),
        })
        .collect()
}

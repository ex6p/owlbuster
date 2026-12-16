use anyhow::Result;
use reqwest::Client;
use serde::Deserialize;
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

const REPO: &str = "ex6p/owlbuster";
const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Deserialize)]
struct GitHubRelease {
    tag_name: String,
    assets: Vec<ReleaseAsset>,
}

#[derive(Debug, Deserialize)]
struct ReleaseAsset {
    name: String,
    browser_download_url: String,
}

pub async fn check_update() -> Result<Option<String>> {
    let client = Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()?;

    let url = format!("https://api.github.com/repos/{}/releases/latest", REPO);
    let resp = client.get(&url)
        .header("User-Agent", "owlbuster")
        .send()
        .await?;

    if !resp.status().is_success() {
        return Ok(None);
    }

    let release: GitHubRelease = resp.json().await?;
    let latest_version = release.tag_name.trim_start_matches('v').to_string();

    if version_gt(&latest_version, CURRENT_VERSION) {
        Ok(Some(latest_version))
    } else {
        Ok(None)
    }
}

fn version_gt(a: &str, b: &str) -> bool {
    let a_parts: Vec<u32> = a.split('.').filter_map(|s| s.parse().ok()).collect();
    let b_parts: Vec<u32> = b.split('.').filter_map(|s| s.parse().ok()).collect();
    
    let max_len = a_parts.len().max(b_parts.len());
    for i in 0..max_len {
        let a_val = a_parts.get(i).copied().unwrap_or(0);
        let b_val = b_parts.get(i).copied().unwrap_or(0);
        if a_val > b_val { return true; }
        if a_val < b_val { return false; }
    }
    false
}

pub async fn install_update() -> Result<()> {
    let client = Client::builder()
        .timeout(std::time::Duration::from_secs(60))
        .build()?;

    let url = format!("https://api.github.com/repos/{}/releases/latest", REPO);
    let resp = client.get(&url)
        .header("User-Agent", "owlbuster")
        .send()
        .await?;

    if !resp.status().is_success() {
        anyhow::bail!("Failed to fetch release info");
    }

    let release: GitHubRelease = resp.json().await?;
    
    // Find the Linux binary asset
    let asset = release.assets.iter()
        .find(|a| a.name.contains("x86_64") && a.name.contains("linux") && (a.name.ends_with(".tar.gz") || a.name.ends_with(".gz")))
        .or_else(|| release.assets.iter().find(|a| a.name.contains("linux") && a.name.contains("x86_64")))
        .ok_or_else(|| anyhow::anyhow!("No suitable binary asset found for Linux x86_64"))?;

    println!("Downloading {}...", asset.name);
    
    let binary_data = client.get(&asset.browser_download_url)
        .header("User-Agent", "owlbuster")
        .send()
        .await?
        .bytes()
        .await?;

    // Get current binary path
    let current_exe = env::current_exe()?;
    let backup_path = current_exe.with_extension("bak");

    // Backup current binary
    fs::copy(&current_exe, &backup_path)?;

    // Extract and replace
    if asset.name.ends_with(".tar.gz") || asset.name.ends_with(".gz") {
        use flate2::read::GzDecoder;
        use tar::Archive;
        use std::io::Cursor;

        let cursor = Cursor::new(binary_data);
        let decoder = GzDecoder::new(cursor);
        let mut archive = Archive::new(decoder);
        
        for entry in archive.entries()? {
            let mut entry = entry?;
            let path = entry.path()?;
            if path.file_name().map(|n| n == "owlbuster").unwrap_or(false) {
                entry.unpack(&current_exe)?;
                break;
            }
        }
    } else {
        // Direct binary
        fs::write(&current_exe, binary_data)?;
    }

    // Make executable
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = fs::metadata(&current_exe)?.permissions();
        perms.set_mode(0o755);
        fs::set_permissions(&current_exe, perms)?;
    }

    // Remove backup on success
    let _ = fs::remove_file(backup_path);

    println!("Updated to version {}", release.tag_name);
    Ok(())
}

pub fn show_update_warning(version: &str) {
    eprintln!("\x1b[33m[!] New version available: {} (current: {})\x1b[0m Run with --up to update", version, CURRENT_VERSION);
}
use anyhow::Result;
use reqwest::Client;
use serde::Deserialize;
use std::env;
use std::fs;
use std::path::PathBuf;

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

    // Get latest release info
    let url = format!("https://api.github.com/repos/{}/releases/latest", REPO);
    let resp = client.get(&url)
        .header("User-Agent", "owlbuster")
        .send()
        .await?;

    if !resp.status().is_success() {
        anyhow::bail!("Failed to fetch release info (rate limited?)");
    }

    let release: GitHubRelease = resp.json().await?;
    let latest_version = release.tag_name.trim_start_matches('v').to_string();
    
    if !version_gt(&latest_version, CURRENT_VERSION) {
        println!("Already up to date (version {})", CURRENT_VERSION);
        return Ok(());
    }

    // Detect current platform
    let (os, arch) = detect_platform();
    let asset_name = format!("owlbuster-{}-{}", arch, os);
    
    let asset = release.assets.iter()
        .find(|a| a.name == asset_name || a.name == format!("{}.exe", asset_name))
        .or_else(|| release.assets.iter().find(|a| a.name.contains(&asset_name)))
        .ok_or_else(|| anyhow::anyhow!("No binary found for {}-{}", arch, os))?;

    println!("Downloading {} from {}...", asset.name, release.tag_name);
    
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

    // Write new binary directly (assets are raw binaries, not archives)
    fs::write(&current_exe, binary_data)?;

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

    println!("Updated to version {}", latest_version);
    Ok(())
}

fn detect_platform() -> (&'static str, &'static str) {
    let os = if cfg!(target_os = "linux") { "linux" }
             else if cfg!(target_os = "macos") { "macos" }
             else if cfg!(target_os = "windows") { "windows" }
             else { "unknown" };
    
    let arch = if cfg!(target_arch = "x86_64") { "x86_64" }
               else if cfg!(target_arch = "aarch64") { "aarch64" }
               else { "unknown" };
    
    (os, arch)
}

pub fn show_update_warning(version: &str) {
    eprintln!("\x1b[33m[!] New version available: {} (current: {})\x1b[0m Run with --up to update", version, CURRENT_VERSION);
}
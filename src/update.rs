use std::{
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    time::Duration,
};

use serde_json::Value;

pub const RELEASES_API: &str =
    "https://api.github.com/repos/mharits197/pc-power-monitor/releases/latest";
pub const RELEASES_PAGE: &str = "https://github.com/mharits197/pc-power-monitor/releases/latest";
const MAX_DOWNLOAD_BYTES: u64 = 64 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq)]
pub struct Release {
    pub version: String,
    pub page_url: String,
    pub asset_url: Option<String>,
    pub asset_size: Option<u64>,
}

pub fn parse_latest(body: &str) -> Result<Release, String> {
    let v: Value =
        serde_json::from_str(body).map_err(|_| "Respons update tidak valid.".to_string())?;
    let tag = v
        .get("tag_name")
        .and_then(|x| x.as_str())
        .ok_or("Tag rilis tidak ditemukan.")?;
    let page_url = v
        .get("html_url")
        .and_then(|x| x.as_str())
        .filter(|u| u.starts_with("https://github.com/"))
        .unwrap_or(RELEASES_PAGE)
        .to_string();
    let version = tag.trim_start_matches('v').trim();
    if version.is_empty() {
        return Err("Tag rilis kosong.".into());
    }
    // Only Windows self-updates by swapping the exe. Linux installs are
    // owned by the package manager (.deb/.rpm/.pkg.tar.zst), so no asset is
    // offered for in-app install; the UI links to the release page instead.
    #[cfg(windows)]
    let asset = v
        .get("assets")
        .and_then(|x| x.as_array())
        .and_then(|assets| {
            assets.iter().find(|a| {
                let name = a.get("name").and_then(|x| x.as_str()).unwrap_or("");
                name.to_ascii_lowercase().ends_with(".exe")
            })
        });
    #[cfg(not(windows))]
    let asset: Option<&Value> = None;
    let asset_url = asset
        .and_then(|a| a.get("browser_download_url"))
        .and_then(|x| x.as_str())
        .filter(|u| u.starts_with("https://github.com/"))
        .map(str::to_string);
    let asset_size = asset.and_then(|a| a.get("size")).and_then(|x| x.as_u64());
    Ok(Release {
        version: version.to_string(),
        page_url,
        asset_url,
        asset_size,
    })
}

fn core_parts(v: &str) -> Vec<u64> {
    v.trim_start_matches('v')
        .split('-')
        .next()
        .unwrap_or("")
        .split('.')
        .map(|p| p.parse::<u64>().unwrap_or(0))
        .collect()
}

pub fn is_newer(current: &str, latest: &str) -> bool {
    if latest.contains('-') {
        return false;
    }
    let a = core_parts(current);
    let b = core_parts(latest);
    let len = a.len().max(b.len());
    for i in 0..len {
        let x = a.get(i).copied().unwrap_or(0);
        let y = b.get(i).copied().unwrap_or(0);
        if y != x {
            return y > x;
        }
    }
    false
}

pub fn check_latest(current: &str) -> Result<Option<Release>, String> {
    let body = ureq::get(RELEASES_API)
        .set("User-Agent", "pc-power-monitor")
        .timeout(Duration::from_secs(6))
        .call()
        .map_err(|_| "Gagal cek update. Cek koneksi internet.".to_string())?
        .into_string()
        .map_err(|_| "Respons update tidak terbaca.".to_string())?;
    let release = parse_latest(&body)?;
    Ok(is_newer(current, &release.version).then_some(release))
}

/// Downloads the release exe to `dest` and verifies it is a PE binary of the expected size.
pub fn download(url: &str, dest: &Path, expected_size: Option<u64>) -> Result<(), String> {
    if !url.starts_with("https://github.com/") {
        return Err("URL unduhan tidak valid.".into());
    }
    let resp = ureq::get(url)
        .set("User-Agent", "pc-power-monitor")
        .timeout(Duration::from_secs(120))
        .call()
        .map_err(|_| "Gagal mengunduh update. Cek koneksi internet.".to_string())?;
    let mut reader = resp.into_reader().take(MAX_DOWNLOAD_BYTES + 1);
    let mut data = Vec::new();
    reader
        .read_to_end(&mut data)
        .map_err(|_| "Unduhan update terputus.".to_string())?;
    if data.len() as u64 > MAX_DOWNLOAD_BYTES {
        return Err("Ukuran update tidak wajar.".into());
    }
    #[cfg(windows)]
    if !data.starts_with(b"MZ") {
        return Err("File update bukan aplikasi Windows yang valid.".into());
    }
    #[cfg(not(windows))]
    if !data.starts_with(b"\x7fELF") {
        return Err("File update bukan aplikasi Linux yang valid.".into());
    }
    if let Some(size) = expected_size {
        if data.len() as u64 != size {
            return Err("Ukuran file update tidak sesuai.".into());
        }
    }
    let mut f = fs::File::create(dest).map_err(|_| "Gagal menulis file update.".to_string())?;
    f.write_all(&data)
        .map_err(|_| "Gagal menulis file update.".to_string())?;
    f.sync_all().ok();
    Ok(())
}

/// Swaps the downloaded exe into place: running exe -> `.old`, new exe -> running path.
/// Returns the restored exe path. Rolls back if the second rename fails.
pub fn apply_update(current_exe: &Path, new_exe: &Path) -> Result<PathBuf, String> {
    let old = PathBuf::from(format!("{}.old", current_exe.display()));
    if old.exists() {
        fs::remove_file(&old).ok();
    }
    fs::rename(current_exe, &old)
        .map_err(|_| "Gagal mengganti exe lama. Pastikan folder dapat ditulis.".to_string())?;
    if fs::rename(new_exe, current_exe).is_err() {
        fs::rename(&old, current_exe).ok();
        return Err("Gagal memasang exe baru.".into());
    }
    Ok(current_exe.to_path_buf())
}

/// Removes a leftover `.old` file from a previous update.
pub fn cleanup_old(current_exe: &Path) {
    let old = PathBuf::from(format!("{}.old", current_exe.display()));
    if old.exists() {
        fs::remove_file(old).ok();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_latest_reads_tag_url_and_asset() {
        let body = r#"{"tag_name":"v0.5.1","html_url":"https://github.com/mharits197/pc-power-monitor/releases/tag/v0.5.1","assets":[{"name":"PC-Power-Monitor-0.5.1.exe","browser_download_url":"https://github.com/mharits197/pc-power-monitor/releases/download/v0.5.1/PC-Power-Monitor-0.5.1.exe","size":8089088}]}"#;
        let r = parse_latest(body).unwrap();
        assert_eq!(r.version, "0.5.1");
        assert_eq!(
            r.page_url,
            "https://github.com/mharits197/pc-power-monitor/releases/tag/v0.5.1"
        );
        #[cfg(windows)]
        {
            assert_eq!(
                r.asset_url.as_deref(),
                Some("https://github.com/mharits197/pc-power-monitor/releases/download/v0.5.1/PC-Power-Monitor-0.5.1.exe")
            );
            assert_eq!(r.asset_size, Some(8089088));
        }
        #[cfg(not(windows))]
        {
            // Linux never offers the Windows exe for in-app install.
            assert_eq!(r.asset_url, None);
            assert_eq!(r.asset_size, None);
        }
        assert!(parse_latest("{}").is_err());
    }

    #[test]
    fn parse_latest_without_exe_asset() {
        let body = r#"{"tag_name":"v0.5.1","html_url":"https://github.com/mharits197/pc-power-monitor/releases/tag/v0.5.1"}"#;
        let r = parse_latest(body).unwrap();
        assert_eq!(r.asset_url, None);
        assert_eq!(r.asset_size, None);
    }

    #[test]
    fn semver_compare() {
        assert!(is_newer("0.5.0", "0.5.1"));
        assert!(is_newer("0.5.0", "0.10.0"));
        assert!(is_newer("v0.9.9", "v1.0.0"));
        assert!(!is_newer("0.5.0", "0.5.0"));
        assert!(!is_newer("0.5.0", "0.4.9"));
        assert!(!is_newer("0.5.0", "0.5.1-beta.1"));
    }

    #[test]
    fn apply_update_swaps_files_and_cleans_old() {
        let dir = std::env::temp_dir().join(format!("ppm-update-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let cur = dir.join("app.exe");
        let new = dir.join("app.exe.new");
        fs::write(&cur, b"old").unwrap();
        fs::write(&new, b"new").unwrap();
        apply_update(&cur, &new).unwrap();
        assert_eq!(fs::read(&cur).unwrap(), b"new");
        assert!(!new.exists());
        assert!(PathBuf::from(format!("{}.old", cur.display())).exists());
        cleanup_old(&cur);
        assert!(!PathBuf::from(format!("{}.old", cur.display())).exists());
        let _ = fs::remove_dir_all(&dir);
    }
}

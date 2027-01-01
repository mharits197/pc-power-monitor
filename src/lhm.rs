use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicBool, Ordering},
};

pub const LHM_DIR: &str = r"C:\Tools\LibreHardwareMonitor";
const LHM_SETUP_PS1: &str = include_str!("lhm-setup.ps1");

const LHM_CONFIG_KEYS: [(&str, &str); 15] = [
    ("runWebServerMenuItem", "true"),
    ("updateIntervalMenuItem", "3"),
    ("minTrayMenuItem", "true"),
    ("minCloseMenuItem", "true"),
    ("startMinMenuItem", "true"),
    ("cpuMenuItem", "true"),
    ("mainboardMenuItem", "false"),
    ("ramMenuItem", "false"),
    ("gpuMenuItem", "false"),
    ("hddMenuItem", "false"),
    ("nicMenuItem", "false"),
    ("psuMenuItem", "false"),
    ("batteryMenuItem", "false"),
    ("fanControllerMenuItem", "false"),
    ("powerMonitorMenuItem", "false"),
];

pub fn lhm_exe_path() -> PathBuf {
    Path::new(LHM_DIR).join("LibreHardwareMonitor.exe")
}

pub fn lhm_installed() -> bool {
    lhm_exe_path().is_file()
}

pub fn apply_lhm_config(existing: &str) -> String {
    if !existing.contains("<appSettings>") {
        let mut out = String::from(
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<configuration>\n  <appSettings>\n",
        );
        for (k, v) in LHM_CONFIG_KEYS {
            out.push_str(&format!("    <add key=\"{k}\" value=\"{v}\" />\n"));
        }
        out.push_str("  </appSettings>\n</configuration>\n");
        return out;
    }
    let mut lines: Vec<String> = existing
        .lines()
        .map(|l| l.trim_end_matches('\r').to_string())
        .collect();
    let mut missing: Vec<(&str, &str)> = Vec::new();
    for (k, v) in LHM_CONFIG_KEYS {
        let needle = format!("key=\"{k}\"");
        if let Some(i) = lines.iter().position(|l| l.contains(&needle)) {
            lines[i] = format!("    <add key=\"{k}\" value=\"{v}\" />");
        } else {
            missing.push((k, v));
        }
    }
    if !missing.is_empty() {
        if let Some(i) = lines.iter().position(|l| l.contains("</appSettings>")) {
            let insert: Vec<String> = missing
                .iter()
                .map(|(k, v)| format!("    <add key=\"{k}\" value=\"{v}\" />"))
                .collect();
            lines.splice(i..i, insert);
        }
    }
    lines.join("\n") + "\n"
}

pub fn setup_result(result_text: &str) -> Result<(), String> {
    let t = result_text.trim_start_matches('\u{feff}').trim();
    if t == "OK" {
        return Ok(());
    }
    if t.is_empty() {
        return Err("Pemasangan LHM gagal.".into());
    }
    Err(t.strip_prefix("ERR:").unwrap_or(t).to_string())
}

pub fn run_lhm_setup() -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    static BUSY: AtomicBool = AtomicBool::new(false);
    if BUSY.swap(true, Ordering::SeqCst) {
        return Err("Pemasangan LHM sedang berjalan.".into());
    }
    struct Unbusy;
    impl Drop for Unbusy {
        fn drop(&mut self) {
            BUSY.store(false, Ordering::SeqCst);
        }
    }
    let _unbusy = Unbusy;

    let tmp = std::env::temp_dir();
    let tag = format!(
        "{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0)
    );
    let script = tmp.join(format!("pc-power-monitor-lhm-setup-{tag}.ps1"));
    let cfg_src = tmp.join(format!("pc-power-monitor-lhm-{tag}.config"));
    let result = tmp.join(format!("pc-power-monitor-lhm-{tag}.txt"));
    let out = (|| -> Result<(), String> {
        let existing =
            match fs::read_to_string(Path::new(LHM_DIR).join("LibreHardwareMonitor.config")) {
                Ok(s) => s,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
                Err(e) => return Err(format!("Gagal membaca config LHM: {e}")),
            };
        fs::write(&cfg_src, apply_lhm_config(&existing))
            .map_err(|e| format!("Gagal menulis config sementara: {e}"))?;
        fs::write(&script, LHM_SETUP_PS1)
            .map_err(|e| format!("Gagal menulis script sementara: {e}"))?;
        let mut child = Command::new("powershell")
            .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"])
            .arg(&script)
            .arg("-ConfigSource")
            .arg(&cfg_src)
            .arg("-ResultFile")
            .arg(&result)
            .creation_flags(0x08000000)
            .spawn()
            .map_err(|e| format!("Gagal menjalankan PowerShell: {e}"))?;
        // Outer PowerShell exits right after UAC; elevated child writes $result when done.
        let mut text = String::new();
        for _ in 0..720 {
            std::thread::sleep(std::time::Duration::from_millis(250));
            if let Ok(t) = fs::read_to_string(&result) {
                if !t.trim_start_matches('\u{feff}').trim().is_empty() {
                    text = t;
                    break;
                }
            }
        }
        let _ = child.kill();
        let _ = child.wait();
        if text.is_empty() {
            return Err("Waktu pemasangan LHM habis.".into());
        }
        setup_result(&text)
    })();
    let _ = fs::remove_file(&script);
    let _ = fs::remove_file(&cfg_src);
    let _ = fs::remove_file(&result);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apply_lhm_config_fresh_creates_minimal_xml() {
        let out = apply_lhm_config("");
        for (k, v) in LHM_CONFIG_KEYS {
            assert!(
                out.contains(&format!("<add key=\"{k}\" value=\"{v}\" />")),
                "missing {k}={v}"
            );
        }
        assert!(out.contains("<configuration>") && out.contains("</appSettings>"));
    }

    #[test]
    fn apply_lhm_config_preserves_other_keys_and_updates_existing() {
        let existing = "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<configuration>\n  <appSettings>\n    <add key=\"/intelcpu/0/load/0/plot\" value=\"false\" />\n    <add key=\"runWebServerMenuItem\" value=\"false\" />\n    <add key=\"updateIntervalMenuItem\" value=\"1\" />\n  </appSettings>\n</configuration>\n";
        let out = apply_lhm_config(existing);
        assert!(out.contains("<add key=\"/intelcpu/0/load/0/plot\" value=\"false\" />"));
        assert!(out.contains("<add key=\"runWebServerMenuItem\" value=\"true\" />"));
        assert!(out.contains("<add key=\"updateIntervalMenuItem\" value=\"3\" />"));
        assert!(!out.contains("<add key=\"runWebServerMenuItem\" value=\"false\" />"));
        assert_eq!(out.matches("</appSettings>").count(), 1);
        assert!(out.contains("<add key=\"cpuMenuItem\" value=\"true\" />"));
    }

    #[test]
    fn setup_result_reads_bom_and_status() {
        assert_eq!(setup_result("\u{feff}OK\r\n"), Ok(()));
        assert_eq!(setup_result("OK"), Ok(()));
        assert_eq!(
            setup_result("\u{feff}ERR:Izin admin dibatalkan."),
            Err("Izin admin dibatalkan.".into())
        );
        assert_eq!(
            setup_result("ERR:Download LHM gagal."),
            Err("Download LHM gagal.".into())
        );
        assert_eq!(setup_result(""), Err("Pemasangan LHM gagal.".into()));
        assert_eq!(
            setup_result("\u{feff}"),
            Err("Pemasangan LHM gagal.".into())
        );
    }
}

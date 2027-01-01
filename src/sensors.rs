use std::{
    process::{Command, Stdio},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

#[cfg(any(windows, test))]
use serde_json::Value;

use crate::store::Sample;

#[cfg(windows)]
pub const LHM_URL: &str = "http://127.0.0.1:8085/data.json";

pub fn parse_number_line(out: &str) -> Option<f64> {
    let first = out.lines().map(str::trim).find(|l| !l.is_empty())?;
    if first.is_empty()
        || !first
            .chars()
            .all(|c| c.is_ascii_digit() || matches!(c, '.' | '-' | '+'))
    {
        return None;
    }
    let n: f64 = first.parse().ok()?;
    n.is_finite().then_some(n)
}

// LHM: "41.5 W" / "41.5" -> ambil angka di awal string (seperti parseFloat)
#[cfg(any(windows, test))]
pub fn parse_leading_number(s: &str) -> Option<f64> {
    let t = s.trim_start();
    let end = t
        .find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | '-' | '+')))
        .unwrap_or(t.len());
    let n: f64 = t[..end].parse().ok()?;
    n.is_finite().then_some(n)
}

#[cfg(any(windows, test))]
pub fn parse_lhm_data(root: &Value) -> Option<f64> {
    fn walk(node: &Value) -> Option<f64> {
        if let Some(obj) = node.as_object() {
            let is_pkg = obj
                .get("Text")
                .and_then(|v| v.as_str())
                .map(|s| s.trim() == "CPU Package")
                .unwrap_or(false);
            if is_pkg {
                if let Some(val) = obj.get("Value").and_then(|v| v.as_str()) {
                    if let Some(n) = parse_leading_number(val) {
                        return Some(n);
                    }
                }
            }
            if let Some(children) = obj.get("Children").and_then(|v| v.as_array()) {
                for c in children {
                    if let Some(n) = walk(c) {
                        return Some(n);
                    }
                }
            }
        }
        None
    }
    walk(root)
}

#[cfg(windows)]
pub fn read_lhm() -> Option<f64> {
    let body = ureq::get(LHM_URL)
        .timeout(Duration::from_millis(2000))
        .call()
        .ok()?
        .into_string()
        .ok()?;
    let v: Value = serde_json::from_str(&body).ok()?;
    parse_lhm_data(&v)
}

pub fn read_nvidia() -> Option<f64> {
    let mut cmd = Command::new("nvidia-smi");
    cmd.args(["--query-gpu=power.draw", "--format=csv,noheader,nounits"])
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    let mut child = cmd.spawn().ok()?;
    let deadline = Instant::now() + Duration::from_millis(1500);
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(20)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    }
    let out = child.wait_with_output().ok()?;
    parse_number_line(&String::from_utf8_lossy(&out.stdout))
}

/// (idle, total) CPU time counters; `cpu_load` turns two readings into a load fraction.
#[cfg(windows)]
pub fn cpu_times() -> Option<(u64, u64)> {
    use windows_sys::Win32::Foundation::FILETIME;
    use windows_sys::Win32::System::Threading::GetSystemTimes;
    let mut idle = FILETIME {
        dwLowDateTime: 0,
        dwHighDateTime: 0,
    };
    let mut kernel = idle;
    let mut user = idle;
    let ok = unsafe { GetSystemTimes(&mut idle, &mut kernel, &mut user) };
    if ok == 0 {
        return None;
    }
    let f = |ft: FILETIME| ((ft.dwHighDateTime as u64) << 32) | ft.dwLowDateTime as u64;
    Some((f(idle), f(kernel) + f(user)))
}

/// Parse the aggregate `cpu` line of /proc/stat into (idle+iowait, total).
#[cfg(any(target_os = "linux", test))]
pub fn parse_proc_stat(text: &str) -> Option<(u64, u64)> {
    let line = text.lines().find(|l| l.starts_with("cpu "))?;
    let fields: Vec<u64> = line
        .split_whitespace()
        .skip(1)
        .filter_map(|f| f.parse().ok())
        .collect();
    if fields.len() < 5 {
        return None;
    }
    let idle = fields[3] + fields[4]; // idle + iowait
                                      // guest/guest_nice (fields 8, 9) are already included in user/nice, so
                                      // only the first 8 columns count toward total.
    let total: u64 = fields.iter().take(8).sum();
    Some((idle, total))
}

#[cfg(target_os = "linux")]
pub fn cpu_times() -> Option<(u64, u64)> {
    parse_proc_stat(&std::fs::read_to_string("/proc/stat").ok()?)
}

#[cfg(not(any(windows, target_os = "linux")))]
pub fn cpu_times() -> Option<(u64, u64)> {
    None
}

pub fn cpu_load(prev: Option<(u64, u64)>, cur: (u64, u64)) -> f64 {
    match prev {
        Some((pi, pt)) if cur.1 > pt => {
            let di = cur.0.saturating_sub(pi);
            let dt = (cur.1 - pt) as f64;
            (1.0 - di as f64 / dt).clamp(0.0, 1.0)
        }
        _ => 0.0,
    }
}

pub fn round1(n: f64) -> f64 {
    (n * 10.0).round() / 10.0
}

pub fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

pub fn cpu_name() -> Option<String> {
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::Registry::{
            RegGetValueW, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ,
        };
        let subkey: Vec<u16> = r"HARDWARE\DESCRIPTION\System\CentralProcessor\0"
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        let value: Vec<u16> = "ProcessorNameString"
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        let mut buf = [0u16; 256];
        let mut size = (buf.len() * 2) as u32;
        let rc = unsafe {
            RegGetValueW(
                HKEY_LOCAL_MACHINE,
                subkey.as_ptr(),
                value.as_ptr(),
                RRF_RT_REG_SZ,
                std::ptr::null_mut(),
                buf.as_mut_ptr() as *mut _,
                &mut size,
            )
        };
        if rc != 0 {
            return None;
        }
        let len = (size as usize / 2).saturating_sub(1).min(buf.len());
        let name = String::from_utf16_lossy(&buf[..len]).trim().to_string();
        (!name.is_empty()).then_some(name)
    }
    #[cfg(target_os = "linux")]
    {
        let text = std::fs::read_to_string("/proc/cpuinfo").ok()?;
        parse_cpuinfo(&text)
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    None
}

/// First `model name` value from /proc/cpuinfo.
#[cfg(any(target_os = "linux", test))]
pub fn parse_cpuinfo(text: &str) -> Option<String> {
    for line in text.lines() {
        if let Some((key, value)) = line.split_once(':') {
            if key.trim() == "model name" {
                let name = value.trim().to_string();
                if !name.is_empty() {
                    return Some(name);
                }
            }
        }
    }
    None
}

/// Approximate base TDP from a CPU name string. Manual override always wins.
pub fn cpu_tdp(name: &str) -> Option<f64> {
    let s = name.to_ascii_lowercase();
    if s.contains("threadripper") {
        return Some(180.0);
    }
    if s.contains("ryzen") {
        let tier = ["ryzen 9", "ryzen 7", "ryzen 5", "ryzen 3"]
            .iter()
            .find(|t| s.contains(**t))
            .and_then(|t| t.chars().last())
            .and_then(|c| c.to_digit(10))?;
        let model = s
            .split_whitespace()
            .find(|w| w.len() >= 3 && w.chars().next().is_some_and(|c| c.is_ascii_digit()))
            .unwrap_or("");
        let starts_7_or_9 = model.starts_with('7') || model.starts_with('9');
        return Some(match tier {
            9 => {
                if starts_7_or_9 {
                    170.0
                } else {
                    105.0
                }
            }
            7 => {
                if model.contains("x3d") {
                    if starts_7_or_9 {
                        120.0
                    } else {
                        105.0
                    }
                } else if model.contains("800x") || model.contains("900x") || model.contains("950x")
                {
                    105.0
                } else {
                    65.0
                }
            }
            _ => 65.0,
        });
    }
    if s.contains("athlon") {
        return Some(65.0);
    }
    if s.contains("pentium") || s.contains("celeron") || s.contains("atom") {
        return Some(55.0);
    }
    if s.contains("core ultra") {
        let k = s.contains(" k") || s.contains("-k");
        return Some(if k { 125.0 } else { 65.0 });
    }
    let tier = ["i9-", "i7-", "i5-", "i3-"]
        .iter()
        .find(|t| s.contains(**t))
        .map(|t| t.as_bytes()[1] - b'0');
    if let Some(tier) = tier {
        let model = s
            .split_whitespace()
            .find(|w| ["i9-", "i7-", "i5-", "i3-"].iter().any(|t| w.contains(t)))
            .and_then(|w| w.split_once('-').map(|(_, m)| m))
            .unwrap_or("");
        let suffix: String = model
            .chars()
            .rev()
            .take_while(|c| c.is_ascii_alphabetic())
            .collect::<String>()
            .chars()
            .rev()
            .collect();
        if model.contains('g') && model.chars().any(|c| c.is_ascii_digit()) {
            return Some(28.0);
        }
        return Some(match suffix.as_str() {
            "k" | "kf" | "ks" => 125.0,
            "hx" => 55.0,
            "h" | "hs" => 45.0,
            "u" | "p" => 28.0,
            _ => match tier {
                9 => 65.0,
                3 => 60.0,
                _ => 65.0,
            },
        });
    }
    None
}

// ---------------------------------------------------------------------------
// Linux sensors: CPU package power from RAPL (powercap) or hwmon, GPU power
// from nvidia-smi or the amdgpu hwmon. RAPL `energy_uj` is root-only on most
// distros since CVE-2020-8694; the app offers a one-click udev rule for that
// (see lhm::run_lhm_setup) and falls back to the load x TDP estimate until
// the counter is readable.

/// Previous RAPL energy readings per package domain, for turning the counters
/// into watts. Each socket wraps independently at its own max_energy_range_uj.
#[derive(Clone, Debug)]
#[allow(dead_code)] // fields are read on Linux only
pub struct RaplPrev {
    pub domains: Vec<(u64, u64)>,
    pub at: Instant,
}

/// Watts between two RAPL readings, handling per-domain counter wraparound.
#[cfg(any(target_os = "linux", test))]
pub fn rapl_watts(prev: &RaplPrev, cur: &[(u64, u64)], now: Instant) -> Option<f64> {
    let dt = now.duration_since(prev.at).as_secs_f64();
    if dt < 0.1 || cur.len() != prev.domains.len() {
        return None;
    }
    let mut delta_total = 0u64;
    for ((prev_energy, prev_max), (energy, max)) in prev.domains.iter().zip(cur) {
        let delta = if energy >= prev_energy {
            energy - prev_energy
        } else {
            // Counter wrapped at this domain's max_energy_range_uj.
            let max = if *max > 0 { *max } else { *prev_max };
            if max == 0 {
                return None;
            }
            max.saturating_sub(*prev_energy) + energy
        };
        delta_total = delta_total.saturating_add(delta);
    }
    let watts = delta_total as f64 / 1_000_000.0 / dt;
    (watts.is_finite() && (0.0..=2000.0).contains(&watts)).then_some(watts)
}

#[cfg(target_os = "linux")]
fn read_u64_file(path: &std::path::Path) -> Option<u64> {
    std::fs::read_to_string(path).ok()?.trim().parse().ok()
}

/// Package RAPL domains: /sys/class/powercap/intel-rapl:N whose name is
/// "package-*". Subdomains (intel-rapl:N:M: core/uncore/dram) are skipped so
/// package power is not double-counted. Also covers AMD CPUs where the
/// intel-rapl driver exposes package domains.
#[cfg(target_os = "linux")]
fn rapl_package_dirs() -> Vec<std::path::PathBuf> {
    let mut dirs = Vec::new();
    let Ok(entries) = std::fs::read_dir("/sys/class/powercap") else {
        return dirs;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        let Some(rest) = name.strip_prefix("intel-rapl:") else {
            continue;
        };
        if rest.contains(':') || rest.parse::<u32>().is_err() {
            continue;
        }
        let dir = entry.path();
        let domain = std::fs::read_to_string(dir.join("name")).unwrap_or_default();
        if domain.trim().starts_with("package") {
            dirs.push(dir);
        }
    }
    dirs.sort();
    dirs
}

/// Per-package-domain (energy_uj, max_energy_range_uj) readings.
/// None when no domain exists or any counter is unreadable (permission).
#[cfg(target_os = "linux")]
fn read_rapl_domains() -> Option<Vec<(u64, u64)>> {
    let dirs = rapl_package_dirs();
    if dirs.is_empty() {
        return None;
    }
    let mut out = Vec::with_capacity(dirs.len());
    for dir in &dirs {
        let energy = read_u64_file(&dir.join("energy_uj"))?;
        let max = read_u64_file(&dir.join("max_energy_range_uj")).unwrap_or(0);
        out.push((energy, max));
    }
    Some(out)
}

/// Instant CPU power from hwmon, in watts: zenpower (core + SoC rails) or any
/// power channel labelled CPU/Package. Values in sysfs are microwatts.
#[cfg(target_os = "linux")]
fn read_hwmon_cpu_power() -> Option<f64> {
    let entries = std::fs::read_dir("/sys/class/hwmon").ok()?;
    for entry in entries.flatten() {
        let dir = entry.path();
        let name = std::fs::read_to_string(dir.join("name")).unwrap_or_default();
        let name = name.trim();
        if name == "zenpower" {
            let mut total_uw = 0u64;
            let mut found = false;
            for i in 1..=4 {
                if let Some(uw) = read_u64_file(&dir.join(format!("power{i}_input"))) {
                    total_uw += uw;
                    found = true;
                }
            }
            if found && total_uw > 0 {
                return Some(total_uw as f64 / 1_000_000.0);
            }
            continue;
        }
        for i in 1..=8 {
            let label = std::fs::read_to_string(dir.join(format!("power{i}_label")))
                .unwrap_or_default()
                .to_ascii_lowercase();
            if label.contains("cpu") || label.contains("package") {
                if let Some(uw) = read_u64_file(&dir.join(format!("power{i}_input"))) {
                    if uw > 0 {
                        return Some(uw as f64 / 1_000_000.0);
                    }
                }
            }
        }
    }
    None
}

/// Live CPU package watts on Linux, or None when no sensor is readable yet.
/// The first RAPL reading only primes the counter, so it returns the hwmon
/// value if there is one and None otherwise (caller estimates that sample).
#[cfg(target_os = "linux")]
pub fn read_cpu_power_linux(prev: &mut Option<RaplPrev>) -> Option<f64> {
    if let Some(domains) = read_rapl_domains() {
        let now = Instant::now();
        let watts = prev.as_ref().and_then(|p| rapl_watts(p, &domains, now));
        *prev = Some(RaplPrev { domains, at: now });
        if watts.is_some() {
            return watts;
        }
    }
    read_hwmon_cpu_power()
}

/// Whether a CPU power sensor exists on this machine at all (readable or not).
/// Cached: the UI asks twice a second and sensor hardware does not hot-plug.
#[cfg(target_os = "linux")]
pub fn cpu_sensor_present() -> bool {
    static PRESENT: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *PRESENT.get_or_init(|| !rapl_package_dirs().is_empty() || read_hwmon_cpu_power().is_some())
}

/// Whether the CPU power sensor can actually be read right now.
#[cfg(target_os = "linux")]
pub fn cpu_sensor_readable() -> bool {
    read_rapl_domains().is_some() || read_hwmon_cpu_power().is_some()
}

/// GPU watts from the amdgpu hwmon (power1_average, else power1_input; µW).
/// Intel iGPU is skipped on purpose: it sits inside the CPU package domain,
/// so counting it again would double-count.
#[cfg(target_os = "linux")]
pub fn read_amd_gpu() -> Option<f64> {
    let cards = std::fs::read_dir("/sys/class/drm").ok()?;
    for card in cards.flatten() {
        let name = card.file_name();
        let name = name.to_string_lossy();
        if !name.starts_with("card") || name.contains('-') {
            continue;
        }
        let hwmon_root = card.path().join("device/hwmon");
        let Ok(hwmons) = std::fs::read_dir(&hwmon_root) else {
            continue;
        };
        for hwmon in hwmons.flatten() {
            let dir = hwmon.path();
            let drv = std::fs::read_to_string(dir.join("name")).unwrap_or_default();
            if drv.trim() != "amdgpu" {
                continue;
            }
            for file in ["power1_average", "power1_input"] {
                if let Some(uw) = read_u64_file(&dir.join(file)) {
                    if uw > 0 {
                        return Some(uw as f64 / 1_000_000.0);
                    }
                }
            }
        }
    }
    None
}

/// GPU watts: NVIDIA via nvidia-smi, plus AMD via hwmon on Linux.
pub fn read_gpu() -> Option<f64> {
    #[cfg(target_os = "linux")]
    {
        read_nvidia().or_else(read_amd_gpu)
    }
    #[cfg(not(target_os = "linux"))]
    read_nvidia()
}

/// Whether the live CPU sensor source answers right now (LHM on Windows,
/// RAPL/hwmon on Linux). Used after the one-click sensor setup.
pub fn cpu_sensor_live() -> bool {
    #[cfg(windows)]
    {
        read_lhm().is_some()
    }
    #[cfg(target_os = "linux")]
    {
        cpu_sensor_readable()
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        false
    }
}

pub fn detect_tdp() -> Option<(String, f64)> {
    let name = cpu_name()?;
    let tdp = cpu_tdp(&name)?;
    Some((name, tdp))
}

/// Reads sensors once. Returns the sample and whether the live CPU sensor
/// source answered (LHM on Windows, RAPL/hwmon on Linux) instead of the
/// load x TDP estimate.
pub fn read_sample(
    cfg: &crate::store::Config,
    cpu_prev: &mut Option<(u64, u64)>,
    rapl_prev: &mut Option<RaplPrev>,
) -> Option<(Sample, bool)> {
    let gpu_raw = read_gpu().unwrap_or(0.0);
    // Keep the load baseline fresh every sample so the estimate is correct
    // the moment the live sensor drops out.
    let cur = cpu_times();
    let load = cpu_load(*cpu_prev, cur.unwrap_or((0, 0)));
    *cpu_prev = cur;
    let estimate = load.clamp(0.0, 1.0) * cfg.tdp_w;

    #[cfg(windows)]
    let _ = rapl_prev;
    #[cfg(windows)]
    let (cpu_w, lhm_ok) = match read_lhm() {
        Some(v) => (v.max(0.0), true),
        None => (estimate, false),
    };
    #[cfg(target_os = "linux")]
    let (cpu_w, lhm_ok) = match read_cpu_power_linux(rapl_prev) {
        Some(v) => (v.max(0.0), true),
        None => (estimate, false),
    };
    #[cfg(not(any(windows, target_os = "linux")))]
    let (cpu_w, lhm_ok) = {
        let _ = rapl_prev;
        (estimate, false)
    };
    let manual = cfg.source == "manual";
    let total = if manual {
        cfg.manual_w
    } else {
        cpu_w + gpu_raw + cfg.baseline_w
    };
    if !total.is_finite() || total < 0.0 {
        return None;
    }
    Some((
        Sample {
            t: now_ms(),
            w: round1(total),
            cpu: if manual { None } else { Some(round1(cpu_w)) },
            gpu: if manual { None } else { Some(round1(gpu_raw)) },
        },
        lhm_ok,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn lhm_parse_finds_cpu_package() {
        let data = json!({
            "Text": "Sensor",
            "Children": [
                { "Text": "GPU", "Value": "12 W", "Children": [] },
                { "Text": "CPU", "Children": [
                    { "Text": "CPU Package", "Value": "41.5 W" }
                ]}
            ]
        });
        assert_eq!(parse_lhm_data(&data), Some(41.5));
        assert_eq!(parse_lhm_data(&json!({ "Text": "x" })), None);
    }

    #[test]
    fn sensor_line_parsing_rejects_junk() {
        assert_eq!(parse_number_line("16.17\n"), Some(16.17));
        assert_eq!(parse_number_line("[N/A]\n"), None);
        assert_eq!(parse_number_line("nan"), None);
        assert_eq!(parse_number_line(""), None);
    }

    #[test]
    fn cpu_tdp_lookup() {
        assert_eq!(
            cpu_tdp("Intel(R) Core(TM) i5-10400F CPU @ 2.90GHz"),
            Some(65.0)
        );
        assert_eq!(cpu_tdp("Intel(R) Core(TM) i7-12700K"), Some(125.0));
        assert_eq!(
            cpu_tdp("Intel(R) Core(TM) i3-10100 CPU @ 3.60GHz"),
            Some(60.0)
        );
        assert_eq!(
            cpu_tdp("Intel(R) Core(TM) i7-13700HX CPU @ 2.10GHz"),
            Some(55.0)
        );
        assert_eq!(cpu_tdp("Intel(R) Core(TM) i5-1135G7 @ 2.40GHz"), Some(28.0));
        assert_eq!(
            cpu_tdp("Intel(R) Celeron(R) N4020 CPU @ 1.10GHz"),
            Some(55.0)
        );
        assert_eq!(cpu_tdp("AMD Ryzen 5 5600 6-Core Processor"), Some(65.0));
        assert_eq!(cpu_tdp("AMD Ryzen 7 5800X 8-Core Processor"), Some(105.0));
        assert_eq!(cpu_tdp("AMD Ryzen 7 7800X3D 8-Core Processor"), Some(120.0));
        assert_eq!(cpu_tdp("AMD Ryzen 9 7950X 16-Core Processor"), Some(170.0));
        assert_eq!(cpu_tdp("AMD Ryzen 9 5950X 16-Core Processor"), Some(105.0));
        assert_eq!(cpu_tdp("Some Unknown CPU"), None);
    }

    #[test]
    fn proc_stat_and_cpuinfo_parsing() {
        let stat = "cpu  100 0 100 800 50 0 0 0 0 0\ncpu0 50 0 50 400 25 0 0 0 0 0\n";
        assert_eq!(parse_proc_stat(stat), Some((850, 1050)));
        // guest/guest_nice are already inside user/nice: must not inflate total.
        let stat_guest = "cpu  100 0 100 800 50 0 0 0 999 999\n";
        assert_eq!(parse_proc_stat(stat_guest), Some((850, 1050)));
        assert_eq!(parse_proc_stat("intr 123\n"), None);
        let cpuinfo = "processor\t: 0\nmodel name\t: AMD Ryzen 5 5600 6-Core Processor\n";
        assert_eq!(
            parse_cpuinfo(cpuinfo).as_deref(),
            Some("AMD Ryzen 5 5600 6-Core Processor")
        );
        assert_eq!(parse_cpuinfo("processor : 0\n"), None);
    }

    #[test]
    fn rapl_watts_delta_and_wrap() {
        let t0 = Instant::now();
        let prev = RaplPrev {
            domains: vec![(1_000_000, 10_000_000)],
            at: t0,
        };
        // +90 J over 2 s = 45 W
        let w = rapl_watts(
            &prev,
            &[(91_000_000, 10_000_000)],
            t0 + Duration::from_secs(2),
        );
        assert_eq!(w, Some(45.0));
        // Wrap: counter reset past max 10_000_000 µJ; 9_000_000 -> 1_000_000
        // is (10_000_000-9_000_000)+1_000_000 = 2 J over 2 s = 1 W.
        let prev = RaplPrev {
            domains: vec![(9_000_000, 10_000_000)],
            at: t0,
        };
        let w = rapl_watts(
            &prev,
            &[(1_000_000, 10_000_000)],
            t0 + Duration::from_secs(2),
        );
        assert_eq!(w, Some(1.0));
        // Two sockets: only the first wraps, second increments by 1 J.
        let prev = RaplPrev {
            domains: vec![(9_000_000, 10_000_000), (1_000_000, 10_000_000)],
            at: t0,
        };
        let w = rapl_watts(
            &prev,
            &[(1_000_000, 10_000_000), (2_000_000, 10_000_000)],
            t0 + Duration::from_secs(2),
        );
        assert_eq!(w, Some(1.5));
        // Too-short interval, socket count change, and absurd values are rejected.
        assert_eq!(
            rapl_watts(
                &prev,
                &[(9_500_000, 10_000_000), (1_000_000, 10_000_000)],
                t0
            ),
            None
        );
        assert_eq!(
            rapl_watts(
                &prev,
                &[(9_500_000, 10_000_000)],
                t0 + Duration::from_secs(2)
            ),
            None
        );
    }

    #[test]
    fn cpu_load_and_estimate() {
        assert_eq!(cpu_load(None, (10, 100)), 0.0);
        assert!((cpu_load(Some((10, 100)), (30, 200)) - 0.8).abs() < 1e-9);
        assert_eq!(cpu_load(Some((10, 100)), (10, 100)), 0.0);
    }
}

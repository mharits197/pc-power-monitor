use std::{
    process::{Command, Stdio},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use serde_json::Value;

use crate::store::Sample;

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
pub fn parse_leading_number(s: &str) -> Option<f64> {
    let t = s.trim_start();
    let end = t
        .find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | '-' | '+')))
        .unwrap_or(t.len());
    let n: f64 = t[..end].parse().ok()?;
    n.is_finite().then_some(n)
}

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
    use std::os::windows::process::CommandExt;
    let mut child = Command::new("nvidia-smi")
        .args(["--query-gpu=power.draw", "--format=csv,noheader,nounits"])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .creation_flags(0x08000000)
        .spawn()
        .ok()?;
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
    #[cfg(not(windows))]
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

pub fn detect_tdp() -> Option<(String, f64)> {
    let name = cpu_name()?;
    let tdp = cpu_tdp(&name)?;
    Some((name, tdp))
}

/// Reads sensors once. Returns the sample and whether LHM was live.
pub fn read_sample(
    cfg: &crate::store::Config,
    cpu_prev: &mut Option<(u64, u64)>,
) -> Option<(Sample, bool)> {
    let gpu_raw = read_nvidia().unwrap_or(0.0);
    let (cpu_w, lhm_ok) = match read_lhm() {
        Some(v) => (v.max(0.0), true),
        None => {
            let cur = cpu_times();
            let load = cpu_load(*cpu_prev, cur.unwrap_or((0, 0)));
            *cpu_prev = cur;
            (load.clamp(0.0, 1.0) * cfg.tdp_w, false)
        }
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
    fn cpu_load_and_estimate() {
        assert_eq!(cpu_load(None, (10, 100)), 0.0);
        assert!((cpu_load(Some((10, 100)), (30, 200)) - 0.8).abs() < 1e-9);
        assert_eq!(cpu_load(Some((10, 100)), (10, 100)), 0.0);
    }
}

use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const KEEP_DAYS: i64 = 90;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Config {
    pub tariff: f64,
    pub baseline_w: f64,
    pub tdp_w: f64,
    pub source: String,
    pub manual_w: f64,
    #[serde(default = "default_tdp_auto")]
    pub tdp_auto: bool,
    /// "system" | "light" | "dark"
    #[serde(default = "default_theme")]
    pub theme: String,
    /// Seconds between sensor samples (1, 2, or 5).
    #[serde(default = "default_sample_secs")]
    pub sample_secs: u64,
}

fn default_tdp_auto() -> bool {
    true
}

fn default_theme() -> String {
    "system".into()
}

fn default_sample_secs() -> u64 {
    2
}

impl Default for Config {
    fn default() -> Self {
        Self {
            tariff: 1444.7,
            baseline_w: 50.0,
            tdp_w: 65.0,
            source: "auto".into(),
            manual_w: 200.0,
            tdp_auto: true,
            theme: default_theme(),
            sample_secs: default_sample_secs(),
        }
    }
}

impl Config {
    pub fn validate(&self) -> Result<(), String> {
        let num = |key: &str, v: f64, ok: fn(f64) -> bool| -> Result<(), String> {
            if v.is_finite() && ok(v) {
                Ok(())
            } else {
                Err(format!("Nilai {key} tidak valid."))
            }
        };
        num("tariff", self.tariff, |n| n > 0.0)?;
        num("baselineW", self.baseline_w, |n| {
            (0.0..=1000.0).contains(&n)
        })?;
        num("tdpW", self.tdp_w, |n| (1.0..=500.0).contains(&n))?;
        num("manualW", self.manual_w, |n| (0.0..=5000.0).contains(&n))?;
        if self.source != "auto" && self.source != "manual" {
            return Err("Nilai source tidak valid.".into());
        }
        if !matches!(self.theme.as_str(), "system" | "light" | "dark") {
            return Err("Nilai theme tidak valid.".into());
        }
        if !matches!(self.sample_secs, 1 | 2 | 5) {
            return Err("Nilai sampleSecs tidak valid.".into());
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Sample {
    pub t: i64,
    pub w: f64,
    #[serde(default)]
    pub cpu: Option<f64>,
    #[serde(default)]
    pub gpu: Option<f64>,
}

pub fn data_dir() -> PathBuf {
    #[cfg(windows)]
    {
        std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."))
            .join("pc-power-monitor")
    }
    #[cfg(target_os = "linux")]
    {
        // XDG Base Directory: $XDG_DATA_HOME or ~/.local/share
        let base = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
            .unwrap_or_else(|| PathBuf::from("."));
        base.join("pc-power-monitor")
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        PathBuf::from(".").join("pc-power-monitor")
    }
}

#[cfg(test)]
pub fn validate_config(v: &Value) -> Result<Config, String> {
    let obj = v.as_object().ok_or("Config tidak valid.")?;
    let num = |key: &str, ok: fn(f64) -> bool| -> Result<f64, String> {
        match obj.get(key).and_then(|x| x.as_f64()) {
            Some(n) if n.is_finite() && ok(n) => Ok(n),
            _ => Err(format!("Nilai {key} tidak valid.")),
        }
    };
    let source = match obj.get("source").and_then(|x| x.as_str()) {
        Some(s) if s == "auto" || s == "manual" => s.to_string(),
        _ => return Err("Nilai source tidak valid.".into()),
    };
    Ok(Config {
        tariff: num("tariff", |n| n > 0.0)?,
        baseline_w: num("baselineW", |n| (0.0..=1000.0).contains(&n))?,
        tdp_w: num("tdpW", |n| (1.0..=500.0).contains(&n))?,
        source,
        manual_w: num("manualW", |n| (0.0..=5000.0).contains(&n))?,
        tdp_auto: obj.get("tdpAuto").and_then(|x| x.as_bool()).unwrap_or(true),
        theme: obj
            .get("theme")
            .and_then(|x| x.as_str())
            .filter(|t| matches!(*t, "system" | "light" | "dark"))
            .unwrap_or("system")
            .to_string(),
        sample_secs: obj
            .get("sampleSecs")
            .and_then(|x| x.as_u64())
            .filter(|n| matches!(n, 1 | 2 | 5))
            .unwrap_or(2),
    })
}

pub fn load_config(dir: &Path) -> Config {
    let mut cfg = Config::default();
    let Ok(text) = fs::read_to_string(dir.join("config.json")) else {
        return cfg;
    };
    let Ok(v) = serde_json::from_str::<Value>(&text) else {
        return cfg;
    };
    let Some(obj) = v.as_object() else {
        return cfg;
    };
    if let Some(n) = obj
        .get("tariff")
        .and_then(|x| x.as_f64())
        .filter(|n| n.is_finite() && *n > 0.0)
    {
        cfg.tariff = n;
    }
    if let Some(n) = obj
        .get("baselineW")
        .and_then(|x| x.as_f64())
        .filter(|n| n.is_finite() && (0.0..=1000.0).contains(n))
    {
        cfg.baseline_w = n;
    }
    if let Some(n) = obj
        .get("tdpW")
        .and_then(|x| x.as_f64())
        .filter(|n| n.is_finite() && (1.0..=500.0).contains(n))
    {
        cfg.tdp_w = n;
    }
    if let Some(n) = obj
        .get("manualW")
        .and_then(|x| x.as_f64())
        .filter(|n| n.is_finite() && (0.0..=5000.0).contains(n))
    {
        cfg.manual_w = n;
    }
    if let Some(s) = obj
        .get("source")
        .and_then(|x| x.as_str())
        .filter(|s| *s == "auto" || *s == "manual")
    {
        cfg.source = s.to_string();
    }
    if let Some(b) = obj.get("tdpAuto").and_then(|x| x.as_bool()) {
        cfg.tdp_auto = b;
    }
    if let Some(t) = obj
        .get("theme")
        .and_then(|x| x.as_str())
        .filter(|t| matches!(*t, "system" | "light" | "dark"))
    {
        cfg.theme = t.to_string();
    }
    if let Some(n) = obj
        .get("sampleSecs")
        .and_then(|x| x.as_u64())
        .filter(|n| matches!(n, 1 | 2 | 5))
    {
        cfg.sample_secs = n;
    }
    cfg
}

pub fn save_config(dir: &Path, cfg: &Config) -> Result<(), String> {
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let text = serde_json::to_string_pretty(cfg).map_err(|e| e.to_string())?;
    fs::write(dir.join("config.json"), text).map_err(|e| e.to_string())
}

pub fn read_samples(dir: &Path) -> Vec<Sample> {
    let Ok(text) = fs::read_to_string(dir.join("history.jsonl")) else {
        return Vec::new();
    };
    text.lines()
        .filter_map(|line| serde_json::from_str::<Sample>(line).ok())
        .collect()
}

pub fn append_sample(dir: &Path, sample: &Sample) {
    if fs::create_dir_all(dir).is_err() {
        return;
    }
    if let Ok(mut f) = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join("history.jsonl"))
    {
        let _ = writeln!(f, "{}", serde_json::to_string(sample).unwrap_or_default());
    }
}

pub fn prune_older_than(dir: &Path, days: i64, now: i64, samples: &mut Vec<Sample>) {
    let cutoff = now - days * 86400000;
    let before = samples.len();
    samples.retain(|s| s.t >= cutoff);
    if samples.len() == before {
        return;
    }
    let body: String = samples
        .iter()
        .filter_map(|s| serde_json::to_string(s).ok())
        .map(|l| l + "\n")
        .collect();
    let _ = fs::write(dir.join("history.jsonl"), body);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(t: i64, w: f64) -> Sample {
        Sample {
            t,
            w,
            cpu: None,
            gpu: None,
        }
    }

    #[test]
    fn config_validation_and_store_roundtrip() {
        let bad = serde_json::json!({ "tariff": -1, "baselineW": 50, "tdpW": 65, "source": "auto", "manualW": 200 });
        assert_eq!(
            validate_config(&bad).unwrap_err(),
            "Nilai tariff tidak valid."
        );
        let good = serde_json::json!({ "tariff": 1352, "baselineW": 50, "tdpW": 65, "source": "manual", "manualW": 250 });
        let cfg = validate_config(&good).unwrap();
        assert_eq!(cfg.tariff, 1352.0);
        assert_eq!(cfg.source, "manual");
        assert!(cfg.tdp_auto);

        let dir = std::env::temp_dir().join(format!("ppm-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        save_config(&dir, &cfg).unwrap();
        let loaded = load_config(&dir);
        assert_eq!(loaded.tariff, 1352.0);
        assert_eq!(loaded.manual_w, 250.0);
        assert!(loaded.tdp_auto);

        append_sample(&dir, &s(1000, 42.5));
        append_sample(&dir, &s(2000, 43.5));
        let mut samples = read_samples(&dir);
        assert_eq!(samples.len(), 2);
        prune_older_than(&dir, KEEP_DAYS, 2000 + KEEP_DAYS * 86400000, &mut samples);
        assert_eq!(samples.len(), 1);
        assert_eq!(read_samples(&dir).len(), 1);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn config_validate_rejects_out_of_range() {
        let cfg = Config {
            tdp_w: 0.5,
            ..Config::default()
        };
        assert_eq!(cfg.validate().unwrap_err(), "Nilai tdpW tidak valid.");
        let cfg = Config {
            source: "other".into(),
            ..Config::default()
        };
        assert_eq!(cfg.validate().unwrap_err(), "Nilai source tidak valid.");
    }
}

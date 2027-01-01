use std::{
    fs,
    path::PathBuf,
    sync::{Arc, Mutex},
};

use crate::{
    sensors::{self, detect_tdp, now_ms, read_sample},
    store::{self, Config, Sample, KEEP_DAYS},
};

pub struct Core {
    pub dir: PathBuf,
    pub config: Config,
    pub samples: Vec<Sample>,
    pub lhm: bool,
    pub cpu_prev: Option<(u64, u64)>,
    pub rapl_prev: Option<sensors::RaplPrev>,
    pub cpu_name: Option<String>,
    pub tdp_detected: Option<f64>,
}

pub type Shared = Arc<Mutex<Core>>;

impl Core {
    pub fn load(dir: PathBuf) -> Self {
        let _ = fs::create_dir_all(&dir);
        let config = store::load_config(&dir);
        let mut samples = store::read_samples(&dir);
        store::prune_older_than(&dir, KEEP_DAYS, now_ms(), &mut samples);
        let detected = detect_tdp();
        let (cpu_name, tdp_detected) = match detected {
            Some((name, tdp)) => (Some(name), Some(tdp)),
            None => (sensors::cpu_name(), None),
        };
        Self {
            dir,
            config,
            samples,
            lhm: false,
            // None: first estimate sample reports 0 load instead of a
            // startup spike measured over a few milliseconds.
            cpu_prev: None,
            rapl_prev: None,
            cpu_name,
            tdp_detected,
        }
    }

    pub fn effective_tdp(&self) -> f64 {
        if self.config.tdp_auto {
            self.tdp_detected.unwrap_or(self.config.tdp_w)
        } else {
            self.config.tdp_w
        }
    }

    pub fn poll_once(&mut self) -> Option<Sample> {
        let mut cfg = self.config.clone();
        cfg.tdp_w = self.effective_tdp();
        let (sample, lhm_ok) = read_sample(&cfg, &mut self.cpu_prev, &mut self.rapl_prev)?;
        self.lhm = lhm_ok;
        store::append_sample(&self.dir, &sample);
        self.samples.push(sample.clone());
        let cutoff = sample.t - KEEP_DAYS * 86400000;
        if self.samples.first().map(|s| s.t < cutoff).unwrap_or(false) {
            self.samples.retain(|s| s.t >= cutoff);
        }
        Some(sample)
    }

    pub fn save_config(&mut self, cfg: Config) -> Result<(), String> {
        cfg.validate()?;
        store::save_config(&self.dir, &cfg)?;
        self.config = cfg;
        Ok(())
    }

    pub fn clear_history(&mut self) -> bool {
        self.samples.clear();
        let _ = fs::create_dir_all(&self.dir);
        fs::write(self.dir.join("history.jsonl"), "").is_ok()
    }
}

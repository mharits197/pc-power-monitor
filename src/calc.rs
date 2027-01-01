use chrono::{Local, TimeZone, Timelike};
use serde::{Deserialize, Serialize};

use crate::store::Sample;

pub const MAX_DT_MS: i64 = 10000;

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Summary {
    pub today_kwh: f64,
    pub today_cost: f64,
    pub month_kwh: f64,
    pub month_cost: f64,
    pub avg_w: f64,
    pub max_w: f64,
    pub max_at: Option<i64>,
    pub min_w: f64,
    pub min_at: Option<i64>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct HistoryRow {
    pub date: String,
    pub kwh: f64,
    pub cost: f64,
    pub avg_w: f64,
    pub max_w: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct SeriesPoint {
    pub t: i64,
    pub w: Option<f64>,
}

pub fn day_key(t: i64) -> String {
    Local
        .timestamp_millis_opt(t)
        .single()
        .map(|d| d.format("%Y-%m-%d").to_string())
        .unwrap_or_default()
}

pub fn month_key(t: i64) -> String {
    day_key(t).chars().take(7).collect()
}

pub fn energy_at(prev: Option<&Sample>, cur: &Sample) -> f64 {
    if let Some(p) = prev {
        let dt = cur.t - p.t;
        if dt > 0 && dt <= MAX_DT_MS {
            return cur.w * dt as f64 / 3.6e9;
        }
    }
    0.0
}

pub fn kwh_of(samples: &[&Sample]) -> f64 {
    (1..samples.len())
        .map(|i| energy_at(Some(samples[i - 1]), samples[i]))
        .sum()
}

pub fn energies(samples: &[Sample]) -> Vec<f64> {
    (0..samples.len())
        .map(|i| {
            energy_at(
                if i > 0 { Some(&samples[i - 1]) } else { None },
                &samples[i],
            )
        })
        .collect()
}

pub fn summarize(samples: &[Sample], tariff: f64, now: i64) -> Summary {
    let today_key = day_key(now);
    let month = month_key(now);
    let today: Vec<&Sample> = samples
        .iter()
        .filter(|s| day_key(s.t) == today_key)
        .collect();
    let today_kwh = kwh_of(&today);
    let e = energies(samples);
    let month_kwh: f64 = samples
        .iter()
        .zip(&e)
        .filter(|(s, _)| month_key(s.t) == month)
        .map(|(_, v)| *v)
        .sum();

    let (avg_w, max_w, max_at, min_w, min_at) = if let Some(first) = today.first() {
        let mut sum = 0.0;
        let mut max = *first;
        let mut min = *first;
        for s in &today {
            sum += s.w;
            if s.w > max.w {
                max = s;
            }
            if s.w < min.w {
                min = s;
            }
        }
        (
            sum / today.len() as f64,
            max.w,
            Some(max.t),
            min.w,
            Some(min.t),
        )
    } else {
        (0.0, 0.0, None, 0.0, None)
    };

    Summary {
        today_kwh,
        today_cost: today_kwh * tariff,
        month_kwh,
        month_cost: month_kwh * tariff,
        avg_w,
        max_w,
        max_at,
        min_w,
        min_at,
    }
}

pub fn history_by_day(samples: &[Sample], tariff: f64, limit: usize) -> Vec<HistoryRow> {
    let e = energies(samples);
    let mut order: Vec<String> = Vec::new();
    let mut groups: std::collections::HashMap<String, (f64, f64, usize, f64)> =
        std::collections::HashMap::new();
    for (i, s) in samples.iter().enumerate() {
        let k = day_key(s.t);
        let g = groups.entry(k.clone()).or_insert_with(|| {
            order.push(k);
            (0.0, 0.0, 0, 0.0)
        });
        g.0 += e[i];
        g.1 += s.w;
        g.2 += 1;
        if s.w > g.3 {
            g.3 = s.w;
        }
    }
    let mut rows: Vec<HistoryRow> = order
        .into_iter()
        .map(|date| {
            let (kwh, sum, n, max_w) = groups[&date];
            HistoryRow {
                date,
                kwh,
                cost: kwh * tariff,
                avg_w: sum / n as f64,
                max_w,
            }
        })
        .collect();
    rows.sort_by(|a, b| b.date.cmp(&a.date));
    rows.truncate(limit);
    rows
}

pub fn series_24h(samples: &[Sample], now: i64) -> Vec<SeriesPoint> {
    let top = now - now.rem_euclid(60_000);
    let first = top - 1439 * 60_000;
    let mut buckets = vec![(0.0f64, 0usize); 1440];
    for s in samples {
        if s.t < first || s.t > now {
            continue;
        }
        let idx = ((s.t - first) / 60_000) as usize;
        if let Some(b) = buckets.get_mut(idx) {
            b.0 += s.w;
            b.1 += 1;
        }
    }
    buckets
        .iter()
        .enumerate()
        .map(|(i, (sum, n))| SeriesPoint {
            t: first + i as i64 * 60_000,
            w: (*n > 0).then(|| sum / *n as f64),
        })
        .collect()
}

pub fn series_7d(samples: &[Sample], now: i64) -> Vec<SeriesPoint> {
    let top = Local
        .timestamp_millis_opt(now)
        .single()
        .map(|d| {
            d.with_minute(0)
                .unwrap()
                .with_second(0)
                .unwrap()
                .with_nanosecond(0)
                .unwrap()
                .timestamp_millis()
        })
        .unwrap_or(now);
    let first = top - 167 * 3600 * 1000;
    let mut buckets = vec![(0.0f64, 0usize); 168];
    for s in samples {
        if s.t < first || s.t > top + 3600 * 1000 - 1 {
            continue;
        }
        let idx = ((s.t - first) / 3600000) as usize;
        if let Some(b) = buckets.get_mut(idx) {
            b.0 += s.w;
            b.1 += 1;
        }
    }
    buckets
        .iter()
        .enumerate()
        .map(|(i, (sum, n))| SeriesPoint {
            t: first + i as i64 * 3600000,
            w: (*n > 0).then(|| sum / *n as f64),
        })
        .collect()
}

pub fn format_number(n: f64, digits: usize) -> String {
    if !n.is_finite() {
        return "-".into();
    }
    let negative = n < 0.0;
    let fixed = format!("{:.*}", digits, n.abs());
    let (int_part, frac) = match fixed.split_once('.') {
        Some((i, f)) => (i, Some(f)),
        None => (fixed.as_str(), None),
    };
    let mut grouped = String::new();
    for (i, c) in int_part.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            grouped.push('.');
        }
        grouped.push(c);
    }
    let mut out = grouped.chars().rev().collect::<String>();
    if let Some(f) = frac {
        out.push(',');
        out.push_str(f);
    }
    if negative {
        out.insert(0, '-');
    }
    out
}

pub fn format_rupiah(n: f64) -> String {
    format!("Rp {}", format_number(n, 2))
}

pub fn hhmm(t: i64) -> String {
    Local
        .timestamp_millis_opt(t)
        .single()
        .map(|d| format!("{:02}:{:02}", d.hour(), chrono::Timelike::minute(&d)))
        .unwrap_or_default()
}

pub fn hhmmss(t: i64) -> String {
    Local
        .timestamp_millis_opt(t)
        .single()
        .map(|d| format!("{:02}:{:02}:{:02}", d.hour(), d.minute(), d.second()))
        .unwrap_or_default()
}

/// Daily history as CSV for spreadsheets. Semicolon separator and decimal
/// commas match Indonesian Excel/LibreOffice defaults.
pub fn history_csv(rows: &[HistoryRow]) -> String {
    let num = |v: f64, decimals: usize| format!("{v:.decimals$}").replace('.', ",");
    let mut out = String::from("tanggal;kwh;biaya_rp;rata_rata_w;puncak_w\n");
    for r in rows {
        out.push_str(&format!(
            "{};{};{};{};{}\n",
            r.date,
            num(r.kwh, 3),
            num(r.cost, 2),
            num(r.avg_w, 1),
            num(r.max_w, 1)
        ));
    }
    out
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
    fn kwh_uses_actual_dt_and_ignores_gaps() {
        let one_sec = [s(0, 100.0), s(2000, 100.0), s(4000, 100.0)];
        let refs: Vec<&Sample> = one_sec.iter().collect();
        assert!((kwh_of(&refs) - 100.0 * 2000.0 * 2.0 / 3.6e9).abs() < 1e-15);
        let gap_samples = [s(0, 100.0), s(60000, 100.0)];
        let gap: Vec<&Sample> = gap_samples.iter().collect();
        assert_eq!(kwh_of(&gap), 0.0);
        let edge_samples = [s(0, 100.0), s(9000, 100.0)];
        let edge: Vec<&Sample> = edge_samples.iter().collect();
        assert!((kwh_of(&edge) - 100.0 * 9000.0 / 3.6e9).abs() < 1e-15);
    }

    #[test]
    fn seventy_watt_one_hour_is_0_07_kwh_and_rp_101_13() {
        let samples: Vec<Sample> = (0..=1800).map(|i| s(i * 2000, 70.0)).collect();
        let refs: Vec<&Sample> = samples.iter().collect();
        assert!((kwh_of(&refs) - 0.07).abs() < 1e-6);
        let now = samples.last().unwrap().t + 1;
        let sum = summarize(&samples, 1444.7, now);
        assert!((sum.month_cost - 101.13).abs() < 0.01);
        assert!((sum.today_kwh - 0.07).abs() < 1e-6);
    }

    #[test]
    fn summarize_stats_and_history() {
        let now = Local
            .with_ymd_and_hms(2026, 12, 30, 12, 0, 0)
            .unwrap()
            .timestamp_millis();
        let samples = vec![s(now - 4000, 100.0), s(now - 2000, 60.0), s(now, 80.0)];
        let sum = summarize(&samples, 1000.0, now);
        assert_eq!(sum.avg_w, 80.0);
        assert_eq!(sum.max_w, 100.0);
        assert_eq!(sum.min_w, 60.0);
        assert_eq!(sum.max_at, Some(now - 4000));
        let hist = history_by_day(&samples, 1000.0, 30);
        assert_eq!(hist.len(), 1);
        assert_eq!(hist[0].max_w, 100.0);
        assert_eq!(hist[0].date, "2026-12-30");
    }

    #[test]
    fn series_7d_has_168_buckets_and_null_for_empty() {
        let now = Local
            .with_ymd_and_hms(2026, 12, 30, 12, 34, 0)
            .unwrap()
            .timestamp_millis();
        let samples = vec![s(now, 50.0), s(now - 1000, 70.0)];
        let out = series_7d(&samples, now);
        assert_eq!(out.len(), 168);
        assert_eq!(out[167].w, Some(60.0));
        assert!(out[0].w.is_none());
    }

    #[test]
    fn series_24h_buckets_per_minute() {
        let now = 1_000_050_000;
        let samples = vec![
            s(now - 25 * 3600 * 1000, 50.0),
            s(now - 1000, 80.0),
            s(now - 2000, 60.0),
            s(now + 1, 90.0),
        ];
        let out = series_24h(&samples, now);
        assert_eq!(out.len(), 1440);
        assert_eq!(out[1439].w, Some(70.0));
        assert!(out[0].w.is_none());
        assert!(out[1].w.is_none());
    }

    #[test]
    fn history_csv_uses_semicolon_and_decimal_comma() {
        let rows = vec![HistoryRow {
            date: "2026-12-31".into(),
            kwh: 1.234,
            cost: 1784.5,
            avg_w: 85.04,
            max_w: 210.0,
        }];
        assert_eq!(
            history_csv(&rows),
            "tanggal;kwh;biaya_rp;rata_rata_w;puncak_w\n2026-12-31;1,234;1784,50;85,0;210,0\n"
        );
        assert_eq!(
            history_csv(&[]),
            "tanggal;kwh;biaya_rp;rata_rata_w;puncak_w\n"
        );
    }

    #[test]
    fn number_and_rupiah_formatting_id() {
        assert_eq!(format_number(1234567.891, 2), "1.234.567,89");
        assert_eq!(format_number(165.0, 0), "165");
        assert_eq!(format_number(-1000.5, 1), "-1.000,5");
        assert_eq!(format_rupiah(139269.0), "Rp 139.269,00");
    }
}

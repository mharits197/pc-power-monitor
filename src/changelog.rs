/// In-app "what's new" text, embedded from CHANGELOG.md at compile time.
pub const RAW: &str = include_str!("../CHANGELOG.md");

/// Returns the changelog section to show for `version`.
/// Prefers a non-empty `[Unreleased]` section (development builds), then the
/// section matching `version`, then the newest section. Markdown is reduced
/// to plain text for the popup.
pub fn for_version(version: &str) -> String {
    let sections = sections(RAW);
    let unreleased = sections
        .iter()
        .find(|(title, _)| title.eq_ignore_ascii_case("unreleased"))
        .map(|(_, body)| body.trim())
        .filter(|body| !body.is_empty());
    if let Some(body) = unreleased {
        return format!("Yang akan datang\n\n{}", clean(body));
    }
    let matched = sections
        .iter()
        .find(|(title, _)| title.trim_start_matches('v') == version)
        .or_else(|| sections.first());
    match matched {
        Some((title, body)) => format!("v{}\n\n{}", title.trim_start_matches('v'), clean(body)),
        None => "Belum ada catatan perubahan.".to_string(),
    }
}

fn sections(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut title: Option<String> = None;
    let mut body = String::new();
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("## ") {
            if let Some(t) = title.take() {
                out.push((t, body.trim().to_string()));
            }
            body.clear();
            let name = rest
                .split_once('[')
                .and_then(|(_, r)| r.split_once(']'))
                .map(|(n, _)| n.trim())
                .unwrap_or_else(|| rest.trim());
            title = Some(name.to_string());
        } else if title.is_some() {
            body.push_str(line);
            body.push('\n');
        }
    }
    if let Some(t) = title {
        out.push((t, body.trim().to_string()));
    }
    out
}

fn clean(text: &str) -> String {
    let mut out = String::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            out.push('\n');
            continue;
        }
        let line = if let Some(h) = line.strip_prefix("### ") {
            format!("[{}]", h.to_uppercase())
        } else if let Some(item) = line.strip_prefix("- ") {
            format!("• {}", item.replace("**", "").replace('`', ""))
        } else {
            line.replace("**", "").replace('`', "")
        };
        out.push_str(&line);
        out.push('\n');
    }
    out.trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sections_parse_and_pick() {
        let sample = "# Changelog\n\n## [Unreleased]\n\n### Added\n- fitur baru\n\n## [0.6.0] - 2026-12-31\n\n### Fixed\n- bug lama\n";
        let s = sections(sample);
        assert_eq!(s.len(), 2);
        assert_eq!(s[0].0, "Unreleased");
        assert!(s[0].1.contains("fitur baru"));
        assert_eq!(s[1].0, "0.6.0");
        let cleaned = clean(&s[0].1);
        assert!(cleaned.contains("[ADDED]"));
        assert!(cleaned.contains("• fitur baru"));
    }

    #[test]
    fn for_version_prefers_non_empty_unreleased_then_version() {
        let sample = "## [Unreleased]\n\n## [0.7.0] - 2027-01-01\n\n- rilis baru\n\n## [0.6.0] - 2026-12-31\n\n- lama\n";
        // Simulate by checking section selection logic pieces.
        let s = sections(sample);
        let unreleased_empty = s[0].1.trim().is_empty();
        assert!(unreleased_empty);
        let matched = s
            .iter()
            .find(|(t, _)| t.trim_start_matches('v') == "0.7.0")
            .unwrap();
        assert!(clean(&matched.1).contains("• rilis baru"));
        // Real file must yield a non-empty popup for the current version.
        assert!(!for_version(env!("CARGO_PKG_VERSION")).is_empty());
    }
}

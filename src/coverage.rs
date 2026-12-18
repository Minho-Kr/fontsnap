//! Script coverage: which code points of a named script block a font maps in its cmap.

use std::collections::HashSet;

/// A named script range set used for coverage reports.
#[derive(Debug, Clone)]
pub struct Script {
    /// Short machine id (used in CLI filters and HTML data attributes).
    pub id: &'static str,
    /// Human readable name.
    pub name: &'static str,
    /// Inclusive code point ranges that make up this script set.
    pub ranges: &'static [(u32, u32)],
    /// What the set means, shown in reports.
    pub note: &'static str,
    /// A short sample for previews.
    pub sample: &'static str,
}

impl Script {
    /// Total number of code points in the set.
    pub fn total(&self) -> usize {
        self.ranges.iter().map(|(a, b)| (b - a + 1) as usize).sum()
    }

    /// Iterate over every code point in the set.
    pub fn codepoints(&self) -> impl Iterator<Item = u32> + '_ {
        self.ranges.iter().flat_map(|&(a, b)| a..=b)
    }
}

/// The script sets fontsnap reports on.
pub const SCRIPTS: &[Script] = &[
    Script {
        id: "latin",
        name: "Latin (Basic)",
        ranges: &[(0x0020, 0x007E)],
        note: "printable ASCII U+0020–U+007E",
        sample: "Aa Bb Cc 123",
    },
    Script {
        id: "latin1",
        name: "Latin-1 Supplement",
        ranges: &[(0x00A0, 0x00FF)],
        note: "U+00A0–U+00FF (Western European accents, symbols)",
        sample: "Àé ñ ß ü",
    },
    Script {
        id: "latinext",
        name: "Latin Extended-A/B",
        ranges: &[(0x0100, 0x024F)],
        note: "U+0100–U+024F (Central/Eastern European, Vietnamese base, etc.)",
        sample: "Ąę Łł Šž Ő",
    },
    Script {
        id: "greek",
        name: "Greek",
        ranges: &[
            (0x0386, 0x0386),
            (0x0388, 0x038A),
            (0x038C, 0x038C),
            (0x038E, 0x03A1),
            (0x03A3, 0x03CE),
        ],
        note: "modern monotonic letters U+0386–U+03CE (69 assigned letters)",
        sample: "Αα Ββ Γγ Ωω",
    },
    Script {
        id: "cyrillic",
        name: "Cyrillic",
        ranges: &[(0x0400, 0x045F)],
        note: "U+0400–U+045F (Russian, Ukrainian, Serbian, Bulgarian...)",
        sample: "Аа Бб Жж Яя",
    },
    Script {
        id: "hangul",
        name: "Hangul Syllables",
        ranges: &[(0xAC00, 0xD7A3)],
        note: "all 11,172 precomposed syllables U+AC00–U+D7A3",
        sample: "가나다 한글",
    },
    Script {
        id: "jamo",
        name: "Hangul Jamo",
        ranges: &[(0x1100, 0x11FF), (0x3131, 0x318E)],
        note: "conjoining Jamo U+1100–U+11FF + compatibility Jamo U+3131–U+318E",
        sample: "ㄱㄴㄷ ㅏㅑㅓ",
    },
    Script {
        id: "hiragana",
        name: "Hiragana",
        ranges: &[(0x3041, 0x3096)],
        note: "U+3041–U+3096",
        sample: "あいう かな",
    },
    Script {
        id: "katakana",
        name: "Katakana",
        ranges: &[(0x30A1, 0x30FC)],
        note: "U+30A1–U+30FC (incl. ・ and ー)",
        sample: "アイウ カナ",
    },
    Script {
        id: "cjk",
        name: "CJK Ideographs (URO 1.1)",
        ranges: &[(0x4E00, 0x9FA5)],
        note: "Unicode 1.1 core CJK Unified Ideographs U+4E00–U+9FA5 (20,902)",
        sample: "永和 天地",
    },
];

/// Look up a script by id.
pub fn script_by_id(id: &str) -> Option<&'static Script> {
    SCRIPTS.iter().find(|s| s.id.eq_ignore_ascii_case(id))
}

/// Coverage result for one script.
#[derive(Debug, Clone, PartialEq)]
pub struct Coverage {
    pub id: &'static str,
    pub name: &'static str,
    pub covered: usize,
    pub total: usize,
    /// Missing code points, compressed into inclusive ranges.
    pub missing: Vec<(u32, u32)>,
}

impl Coverage {
    /// Percentage 0..=100.
    pub fn percent(&self) -> f64 {
        if self.total == 0 {
            0.0
        } else {
            self.covered as f64 * 100.0 / self.total as f64
        }
    }

    pub fn missing_count(&self) -> usize {
        self.total - self.covered
    }
}

/// Compute coverage of one script against a cmap code point set.
pub fn coverage_for(script: &Script, cmap: &HashSet<u32>) -> Coverage {
    let mut covered = 0;
    let mut missing: Vec<(u32, u32)> = Vec::new();
    for cp in script.codepoints() {
        if cmap.contains(&cp) {
            covered += 1;
        } else {
            match missing.last_mut() {
                Some(last) if last.1 + 1 == cp => last.1 = cp,
                _ => missing.push((cp, cp)),
            }
        }
    }
    Coverage {
        id: script.id,
        name: script.name,
        covered,
        total: script.total(),
        missing,
    }
}

/// Compute coverage for every known script.
pub fn coverage_all(cmap: &HashSet<u32>) -> Vec<Coverage> {
    SCRIPTS.iter().map(|s| coverage_for(s, cmap)).collect()
}

/// Format missing ranges like `U+0041, U+0100–U+017F (128)`; at most `limit` entries.
pub fn format_missing(ranges: &[(u32, u32)], limit: usize) -> String {
    let mut parts: Vec<String> = ranges
        .iter()
        .take(limit)
        .map(|&(a, b)| {
            if a == b {
                let pr = printable(a);
                if pr.is_empty() {
                    format!("U+{:04X}", a)
                } else {
                    format!("U+{:04X} {}", a, pr)
                }
            } else {
                format!("U+{:04X}–U+{:04X} ({})", a, b, b - a + 1)
            }
        })
        .collect();
    if ranges.len() > limit {
        parts.push(format!("… and {} more ranges", ranges.len() - limit));
    }
    parts.join(", ")
}

fn printable(cp: u32) -> String {
    match char::from_u32(cp) {
        Some(c) if !c.is_control() && !c.is_whitespace() => format!("'{c}'"),
        _ => String::new(),
    }
    .trim()
    .to_string()
}

/// Draw a simple text bar like `██████░░░░` for a percentage.
pub fn bar(percent: f64, width: usize) -> String {
    let filled = ((percent / 100.0) * width as f64).round() as usize;
    let filled = filled.min(width);
    format!("{}{}", "█".repeat(filled), "░".repeat(width - filled))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn script_totals_are_correct() {
        assert_eq!(script_by_id("hangul").unwrap().total(), 11_172);
        assert_eq!(script_by_id("latin").unwrap().total(), 95);
        assert_eq!(script_by_id("greek").unwrap().total(), 69);
        assert_eq!(script_by_id("cyrillic").unwrap().total(), 96);
        assert_eq!(script_by_id("cjk").unwrap().total(), 20_902);
        assert_eq!(script_by_id("jamo").unwrap().total(), 256 + 94);
    }

    #[test]
    fn coverage_math_with_cmap_set() {
        // ASCII letters and digits only: 26+26+10 = 62 of 95.
        let cmap: HashSet<u32> = ('A'..='Z')
            .chain('a'..='z')
            .chain('0'..='9')
            .map(|c| c as u32)
            .collect();
        let cov = coverage_for(script_by_id("latin").unwrap(), &cmap);
        assert_eq!(cov.covered, 62);
        assert_eq!(cov.total, 95);
        assert_eq!(cov.missing_count(), 33);
        assert!((cov.percent() - 62.0 * 100.0 / 95.0).abs() < 1e-9);
        // Missing ranges: 0x20-0x2F, 0x3A-0x40, 0x5B-0x60, 0x7B-0x7E
        assert_eq!(
            cov.missing,
            vec![(0x20, 0x2F), (0x3A, 0x40), (0x5B, 0x60), (0x7B, 0x7E)]
        );
    }

    #[test]
    fn hangul_partial_coverage() {
        // First 2,350 syllables mapped (count only, not the real KS X 1001 set).
        let cmap: HashSet<u32> = (0xAC00..0xAC00 + 2350).collect();
        let cov = coverage_for(script_by_id("hangul").unwrap(), &cmap);
        assert_eq!(cov.covered, 2350);
        assert_eq!(cov.missing, vec![(0xAC00 + 2350, 0xD7A3)]);
        let p = cov.percent();
        assert!(p > 21.0 && p < 21.1, "{p}");
    }

    #[test]
    fn empty_and_full_coverage() {
        let empty = HashSet::new();
        for c in coverage_all(&empty) {
            assert_eq!(c.covered, 0);
            assert_eq!(c.percent(), 0.0);
        }
        let s = script_by_id("greek").unwrap();
        let full: HashSet<u32> = s.codepoints().collect();
        let c = coverage_for(s, &full);
        assert_eq!(c.percent(), 100.0);
        assert!(c.missing.is_empty());
    }

    #[test]
    fn missing_formatting_and_bar() {
        let s = format_missing(&[(0x41, 0x41), (0x100, 0x17F)], 10);
        assert_eq!(s, "U+0041 'A', U+0100–U+017F (128)");
        let s = format_missing(&[(1, 1), (3, 3), (5, 5)], 2);
        assert!(s.ends_with("… and 1 more ranges"));
        assert_eq!(bar(50.0, 10), "█████░░░░░");
        assert_eq!(bar(100.0, 4), "████");
    }
}

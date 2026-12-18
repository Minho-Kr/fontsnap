//! Folder scanning and duplicate detection (same family + style).

use crate::fontinfo::is_font_path;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Recursively (or not) list font files under `dir`, sorted.
pub fn find_fonts(dir: &Path, recursive: bool) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&d) else { continue };
        for e in rd.flatten() {
            let p = e.path();
            let Ok(ft) = e.file_type() else { continue };
            if ft.is_dir() {
                if recursive {
                    stack.push(p);
                }
            } else if is_font_path(&p) {
                out.push(p);
            }
        }
    }
    out.sort();
    out
}

/// Normalise a family name for comparison: lowercase alphanumerics only.
pub fn norm_family(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(|c| c.to_lowercase())
        .collect()
}

/// Normalise a style name; Regular/Book/Normal/Roman are the same style.
pub fn norm_style(s: &str) -> String {
    let n = norm_family(s);
    match n.as_str() {
        "" | "regular" | "book" | "normal" | "roman" | "plain" => "regular".into(),
        "oblique" => "italic".into(),
        "boldoblique" => "bolditalic".into(),
        _ => n,
    }
}

/// Minimal record needed for dedupe.
#[derive(Debug, Clone)]
pub struct DedupeItem {
    pub family: String,
    pub style: String,
    pub codepoints: usize,
    pub path: String,
}

/// For each item, `Some(primary_index)` if it duplicates another item's family+style.
/// The primary of a group is the one with the most code points (ties: earliest).
pub fn mark_duplicates(items: &[DedupeItem]) -> Vec<Option<usize>> {
    let mut groups: HashMap<(String, String), Vec<usize>> = HashMap::new();
    for (i, it) in items.iter().enumerate() {
        groups
            .entry((norm_family(&it.family), norm_style(&it.style)))
            .or_default()
            .push(i);
    }
    let mut out = vec![None; items.len()];
    for idxs in groups.values() {
        if idxs.len() < 2 {
            continue;
        }
        let primary = *idxs
            .iter()
            .max_by(|&&a, &&b| items[a].codepoints.cmp(&items[b].codepoints).then(b.cmp(&a)))
            .unwrap();
        for &i in idxs {
            if i != primary {
                out[i] = Some(primary);
            }
        }
    }
    out
}

/// Duplicate groups as lists of indices (primary first), sorted by first index.
pub fn duplicate_groups(items: &[DedupeItem]) -> Vec<Vec<usize>> {
    let marks = mark_duplicates(items);
    let mut by_primary: HashMap<usize, Vec<usize>> = HashMap::new();
    for (i, m) in marks.iter().enumerate() {
        if let Some(p) = m {
            by_primary.entry(*p).or_default().push(i);
        }
    }
    let mut groups: Vec<Vec<usize>> = by_primary
        .into_iter()
        .map(|(p, mut rest)| {
            rest.sort();
            let mut g = vec![p];
            g.extend(rest);
            g
        })
        .collect();
    groups.sort_by_key(|g| *g.iter().min().unwrap());
    groups
}

#[cfg(test)]
mod tests {
    use super::*;

    fn it(f: &str, s: &str, n: usize, p: &str) -> DedupeItem {
        DedupeItem { family: f.into(), style: s.into(), codepoints: n, path: p.into() }
    }

    #[test]
    fn dedupe_by_family_and_style() {
        let items = vec![
            it("Noto Sans", "Regular", 100, "a/NotoSans-Regular.ttf"),
            it("NotoSans", "Book", 300, "b/NotoSans.otf"),
            it("Noto Sans", "Bold", 100, "a/NotoSans-Bold.ttf"),
            it("noto-sans", "regular", 300, "c/copy.ttf"),
            it("Other", "Regular", 5, "o.ttf"),
        ];
        let marks = mark_duplicates(&items);
        // Primary is index 1 (300 cps, earliest among ties with 3).
        assert_eq!(marks, vec![Some(1), None, None, Some(1), None]);
        assert_eq!(duplicate_groups(&items), vec![vec![1, 0, 3]]);
    }

    #[test]
    fn no_duplicates_when_styles_differ() {
        let items = vec![it("A", "Italic", 1, "1"), it("A", "Oblique", 1, "2"), it("A", "Bold", 1, "3")];
        // Oblique is treated as Italic.
        assert_eq!(mark_duplicates(&items), vec![None, Some(0), None]);
        assert_eq!(norm_style("Book"), "regular");
        assert_eq!(norm_family("Noto Sans CJK-KR"), "notosanscjkkr");
    }
}

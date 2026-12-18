//! Tests against fonts installed on the machine. Skipped (pass) when none are found.

use fontsnap::coverage::coverage_all;
use fontsnap::fontinfo::FontFile;
use std::path::{Path, PathBuf};

fn find_font(exts: &[&str]) -> Option<PathBuf> {
    for dir in ["/usr/share/fonts", "/usr/local/share/fonts", "/Library/Fonts", "C:\\Windows\\Fonts"] {
        let found = fontsnap::catalog::find_fonts(Path::new(dir), true);
        if let Some(p) = found.into_iter().find(|p| {
            let e = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
            exts.contains(&e.as_str())
        }) {
            return Some(p);
        }
    }
    None
}

#[test]
fn real_font_metadata_and_render() {
    let Some(p) = find_font(&["ttf", "otf"]) else {
        eprintln!("no system fonts found; skipping");
        return;
    };
    let f = FontFile::open(&p).unwrap();
    let info = f.face_info(0).unwrap();
    assert!(!info.family.is_empty());
    assert!(info.glyph_count > 0);
    let cov = coverage_all(&info.cmap);
    assert_eq!(cov.len(), fontsnap::coverage::SCRIPTS.len());
    if let Ok(font) = fontsnap::render::load_font(&f.data, 0) {
        let sheet = fontsnap::specimen::specimen_sheet(vec![font], 0, &info, 800, &[]);
        let c = sheet.render();
        assert!(c.height > 400);
        assert!(c.px.iter().any(|&b| b < 128), "something dark was drawn");
    }
}

#[test]
fn real_collection_face_extracts_and_parses() {
    let Some(p) = find_font(&["ttc"]) else {
        eprintln!("no font collection found; skipping");
        return;
    };
    let f = FontFile::open(&p).unwrap();
    let bytes = f.face_bytes(0).unwrap();
    let face = ttf_parser::Face::parse(&bytes, 0).expect("extracted face parses");
    let orig = f.face_info(0).unwrap();
    assert_eq!(face.number_of_glyphs(), orig.glyph_count);
}

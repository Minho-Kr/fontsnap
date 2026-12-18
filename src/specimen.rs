//! Specimen sheet, compare sheet and preview content.

use crate::coverage::{coverage_all, Coverage};
use crate::fontinfo::{weight_name, FaceInfo};
use crate::render::{Item, Sheet, ACCENT, GRAY, INK, WATERFALL_SIZES};
use ab_glyph::FontRef;

pub const UPPER: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
pub const LOWER: &str = "abcdefghijklmnopqrstuvwxyz";
pub const DIGITS: &str = "0123456789 ½ ¼ € £ ¥ $ % ‰";
pub const PUNCT: &str = "! \" # & ' ( ) * + , - . / : ; < = > ? @ [ \\ ] ^ _ ` { | } ~ – — “ ” ‘ ’ … •";

/// Sample sentences keyed by script id (shown when the font covers the script).
pub const SENTENCES: &[(&str, &str)] = &[
    ("latin", "The quick brown fox jumps over the lazy dog. Sphinx of black quartz, judge my vow!"),
    ("latin1", "Voix ambiguë d’un cœur qui, au zéphyr, préfère les jattes de kiwis. Fußgänger überqueren die Straße."),
    ("latinext", "Příliš žluťoučký kůň úpěl ďábelské ódy. Zażółć gęślą jaźń."),
    ("greek", "Ξεσκεπάζω την ψυχοφθόρα βδελυγμία. Γαζέες και μυρτιές δεν θα βρω πια στο χρυσαφί ξέφωτο."),
    ("cyrillic", "Съешь же ещё этих мягких французских булок, да выпей чаю."),
    ("hangul", "다람쥐 헌 쳇바퀴에 타고파. 키스의 고유조건은 입술끼리 만나야 하고 특별한 기술은 필요치 않다."),
    ("jamo", "ㄱ ㄴ ㄷ ㄹ ㅁ ㅂ ㅅ ㅇ ㅈ ㅊ ㅋ ㅌ ㅍ ㅎ ㅏ ㅑ ㅓ ㅕ ㅗ ㅛ ㅜ ㅠ ㅡ ㅣ"),
    ("hiragana", "いろはにほへと ちりぬるを わかよたれそ つねならむ"),
    ("katakana", "イロハニホヘト チリヌルヲ ワカヨタレソ ツネナラム"),
    ("cjk", "天地玄黃 宇宙洪荒 日月盈昃 辰宿列張 永和九年"),
];

pub fn sentence_for(id: &str) -> Option<&'static str> {
    SENTENCES.iter().find(|(k, _)| *k == id).map(|(_, s)| *s)
}

/// Default waterfall sample: first well-covered script's sample, else Latin.
pub fn waterfall_sample(cov: &[Coverage]) -> String {
    let good = |id: &str| cov.iter().any(|c| c.id == id && c.percent() >= 90.0);
    let mut s = String::new();
    if good("latin") {
        s.push_str("Handgloves 0123 ");
    }
    if good("hangul") {
        s.push_str("한글 글꼴 ");
    }
    if good("hiragana") && good("katakana") {
        s.push_str("かなカナ ");
    }
    if good("cjk") {
        s.push_str("永和天地 ");
    }
    if good("cyrillic") {
        s.push_str("Шрифт ");
    }
    if good("greek") {
        s.push_str("Γράμμα ");
    }
    if s.is_empty() {
        s.push_str("Handgloves 0123");
    }
    s.trim_end().to_string()
}

/// Scripts worth showing for a font (>= threshold percent).
pub fn shown_scripts(cov: &[Coverage], threshold: f64) -> Vec<&'static str> {
    cov.iter().filter(|c| c.percent() >= threshold).map(|c| c.id).collect()
}

pub fn meta_line(info: &FaceInfo) -> String {
    let mut parts = vec![
        info.family.clone(),
        info.style.clone(),
        format!("weight {} ({})", info.weight, weight_name(info.weight)),
        format!("{} glyphs", info.glyph_count),
        format!("{} code points", info.cmap.len()),
        format!("{} UPM", info.units_per_em),
    ];
    if info.monospaced {
        parts.push("monospaced".into());
    }
    if info.variable {
        parts.push("variable".into());
    }
    if !info.version.is_empty() {
        parts.push(info.version.clone());
    }
    parts.join("  ·  ")
}

/// Build the single-font specimen sheet. Font 0 is the specimen font, `label` the label font index.
pub fn specimen_sheet<'a>(
    fonts: Vec<FontRef<'a>>,
    label: usize,
    info: &FaceInfo,
    width: u32,
    custom: &[String],
) -> Sheet<'a> {
    let cov = coverage_all(&info.cmap);
    let mut sh = Sheet::new(fonts, label, width);
    sh.paragraph(0, &info.full_name, 52.0, INK, 0.0);
    sh.paragraph(label, &meta_line(info), 15.0, GRAY, 10.0);
    let path_line = format!("{}{}", info.path.display(), if info.index > 0 { format!(" #{}", info.index) } else { String::new() });
    sh.paragraph(label, &path_line, 13.0, GRAY, 6.0);
    sh.push(Item::Rule, 16.0);

    let section = |sh: &mut Sheet<'a>, title: &str| {
        sh.text(label, &title.to_uppercase(), 13.0, ACCENT, 24.0);
    };
    if !custom.is_empty() {
        section(&mut sh, "Your text");
        for t in custom {
            sh.paragraph(0, t, 36.0, INK, 10.0);
        }
    }
    let latin_ok = cov.iter().any(|c| c.id == "latin" && c.percent() >= 50.0);
    if latin_ok {
        section(&mut sh, "Uppercase");
        sh.paragraph(0, UPPER, 44.0, INK, 8.0);
        section(&mut sh, "Lowercase");
        sh.paragraph(0, LOWER, 44.0, INK, 8.0);
        section(&mut sh, "Digits & currency");
        sh.paragraph(0, DIGITS, 36.0, INK, 8.0);
        section(&mut sh, "Punctuation");
        sh.paragraph(0, PUNCT, 32.0, INK, 8.0);
    }
    let scripts = shown_scripts(&cov, 50.0);
    if !scripts.is_empty() {
        section(&mut sh, "Sample sentences");
        for id in &scripts {
            if let Some(s) = sentence_for(id) {
                sh.paragraph(0, s, 26.0, INK, 12.0);
            }
        }
    }
    section(&mut sh, "Waterfall (px)");
    let sample = waterfall_sample(&cov);
    for &px in WATERFALL_SIZES {
        sh.push(
            Item::Text {
                font: 0,
                text: sample.clone(),
                px,
                color: INK,
                x: 0.0,
                side_label: Some(format!("{}", px as u32)),
            },
            px * 0.3 + 4.0,
        );
    }
    sh.push(Item::Rule, 20.0);
    section(&mut sh, "Script coverage");
    for c in &cov {
        sh.push(
            Item::Bar {
                name: format!("{} ({}/{})", c.name, c.covered, c.total),
                percent: c.percent(),
            },
            8.0,
        );
    }
    sh.text(label, "Made with fontsnap", 11.0, GRAY, 24.0);
    sh
}

/// Build a compare sheet: fonts[0..n] are the compared faces; each row label uses that font itself.
pub fn compare_sheet<'a>(
    fonts: Vec<FontRef<'a>>,
    infos: &[FaceInfo],
    texts: &[String],
    px: f32,
    width: u32,
) -> Sheet<'a> {
    let mut sh = Sheet::new(fonts, 0, width);
    let names: Vec<String> = infos.iter().map(|i| i.full_name.clone()).collect();
    sh.text(0, "Font comparison", 30.0, INK, 0.0);
    sh.paragraph(0, &names.join("  vs  "), 14.0, GRAY, 8.0);
    for (ti, text) in texts.iter().enumerate() {
        sh.push(Item::Rule, 18.0);
        sh.text(0, &format!("SAMPLE {}", ti + 1), 12.0, ACCENT, 14.0);
        for (fi, info) in infos.iter().enumerate() {
            // Label in the font itself.
            sh.text(fi, &info.full_name, 14.0, GRAY, 14.0);
            sh.paragraph(fi, text, px, INK, 4.0);
        }
    }
    sh.push(Item::Rule, 18.0);
    sh.text(0, "SCRIPT COVERAGE", 12.0, ACCENT, 14.0);
    for (fi, info) in infos.iter().enumerate() {
        sh.text(fi, &info.full_name, 14.0, INK, 12.0);
        for c in coverage_all(&info.cmap) {
            if c.covered > 0 {
                sh.push(Item::Bar { name: c.name.to_string(), percent: c.percent() }, 4.0);
            }
        }
    }
    sh
}

/// Preview text for catalogs: samples of up to 3 well-covered scripts, East Asian scripts
/// prioritised after Latin because they distinguish fonts best.
pub fn preview_text(cov: &[Coverage]) -> String {
    const ORDER: &[&str] = &["latin", "hangul", "cjk", "hiragana", "cyrillic", "greek"];
    let mut parts = Vec::new();
    for id in ORDER {
        if cov.iter().any(|c| c.id == *id && c.percent() >= 90.0) {
            if let Some(s) = crate::coverage::script_by_id(id) {
                parts.push(s.sample);
            }
        }
        if parts.len() >= 3 {
            break;
        }
    }
    if parts.is_empty() {
        "Aa Bb Cc 123".into()
    } else {
        parts.join("  ")
    }
}

/// Choose default compare texts: Latin first, then the scripts where the fonts differ most
/// (at least one font must cover the script well). At most 4 sentences plus an alphabet line.
pub fn default_compare_texts(infos: &[FaceInfo]) -> Vec<String> {
    let all: Vec<Vec<Coverage>> = infos.iter().map(|i| coverage_all(&i.cmap)).collect();
    let mut cands: Vec<(f64, &str, &str)> = Vec::new();
    for (id, sentence) in SENTENCES {
        if matches!(*id, "latin1" | "jamo" | "katakana") {
            continue;
        }
        let ps: Vec<f64> = all
            .iter()
            .map(|cov| cov.iter().find(|c| c.id == *id).map(|c| c.percent()).unwrap_or(0.0))
            .collect();
        let max = ps.iter().cloned().fold(0.0, f64::max);
        let min = ps.iter().cloned().fold(100.0, f64::min);
        if max >= 80.0 {
            let score = if *id == "latin" { 1000.0 } else { max - min };
            cands.push((score, id, sentence));
        }
    }
    // Stable sort keeps the table order for equal scores.
    cands.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    let mut out: Vec<String> = cands.iter().take(4).map(|c| c.2.to_string()).collect();
    if out.is_empty() {
        out.push(SENTENCES[0].1.to_string());
    }
    out.push(format!("{UPPER} {LOWER} 0123456789"));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn waterfall_sample_follows_coverage() {
        let mut cmap: HashSet<u32> = (0x20..=0x7E).collect();
        cmap.extend(0xAC00..=0xD7A3);
        let cov = coverage_all(&cmap);
        let s = waterfall_sample(&cov);
        assert!(s.contains("Handgloves") && s.contains("한글"));
        assert_eq!(shown_scripts(&cov, 50.0), vec!["latin", "hangul"]);
        assert_eq!(preview_text(&cov), "Aa Bb Cc 123  가나다 한글");
    }
}

//! fontsnap — see any font at a glance: specimen sheets, script coverage,
//! side-by-side comparison and folder catalogs.

pub mod catalog;
pub mod coverage;
pub mod fontinfo;
pub mod html;
pub mod render;
pub mod sfnt;
pub mod specimen;

/// Minimal JSON string escaping for the `--json` outputs.
pub fn json_str(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

#[cfg(test)]
mod tests {
    #[test]
    fn json_escape() {
        assert_eq!(super::json_str("a\"b\\c\n\u{1}"), "\"a\\\"b\\\\c\\n\\u0001\"");
    }
}

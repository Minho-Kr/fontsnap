//! Font loading and metadata via ttf-parser.

use anyhow::{anyhow, Context, Result};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use ttf_parser::{name_id, Face, PlatformId};

/// Metadata about one face inside a font file.
#[derive(Debug, Clone)]
pub struct FaceInfo {
    pub path: PathBuf,
    pub index: u32,
    pub family: String,
    pub style: String,
    pub full_name: String,
    pub version: String,
    pub designer: String,
    pub glyph_count: u16,
    pub units_per_em: u16,
    pub weight: u16,
    pub italic: bool,
    pub monospaced: bool,
    pub variable: bool,
    pub format: &'static str,
    pub file_size: u64,
    pub cmap: HashSet<u32>,
}

/// A loaded font file (raw bytes kept so faces can be rendered and embedded).
pub struct FontFile {
    pub path: PathBuf,
    pub data: Vec<u8>,
}

impl FontFile {
    pub fn open(path: &Path) -> Result<Self> {
        let data = std::fs::read(path).with_context(|| format!("reading {}", path.display()))?;
        Ok(Self {
            path: path.to_path_buf(),
            data,
        })
    }

    /// Number of faces (1 for plain TTF/OTF, N for collections).
    pub fn face_count(&self) -> u32 {
        ttf_parser::fonts_in_collection(&self.data).unwrap_or(1)
    }

    pub fn is_collection(&self) -> bool {
        self.data.starts_with(b"ttcf")
    }

    pub fn face_info(&self, index: u32) -> Result<FaceInfo> {
        let face = Face::parse(&self.data, index)
            .map_err(|e| anyhow!("{}: face {}: {}", self.path.display(), index, e))?;
        let family = best_name(&face, &[name_id::TYPOGRAPHIC_FAMILY, name_id::FAMILY])
            .unwrap_or_else(|| file_stem(&self.path));
        let style = best_name(&face, &[name_id::TYPOGRAPHIC_SUBFAMILY, name_id::SUBFAMILY])
            .unwrap_or_else(|| "Regular".to_string());
        let full_name = best_name(&face, &[name_id::FULL_NAME])
            .unwrap_or_else(|| format!("{family} {style}"));
        let version = best_name(&face, &[name_id::VERSION]).unwrap_or_default();
        let designer = best_name(&face, &[name_id::DESIGNER, name_id::MANUFACTURER])
            .unwrap_or_default();
        let format = if self.is_collection() {
            "collection"
        } else if self.data.starts_with(b"OTTO") {
            "opentype"
        } else {
            "truetype"
        };
        Ok(FaceInfo {
            path: self.path.clone(),
            index,
            family,
            style,
            full_name,
            version,
            designer,
            glyph_count: face.number_of_glyphs(),
            units_per_em: face.units_per_em(),
            weight: face.weight().to_number(),
            italic: face.is_italic(),
            monospaced: face.is_monospaced(),
            variable: face.is_variable(),
            format,
            file_size: self.data.len() as u64,
            cmap: cmap_set(&face),
        })
    }

    /// Bytes of a single face suitable for embedding in CSS @font-face.
    /// Collections are split into a standalone sfnt because browsers don't load .ttc reliably.
    pub fn face_bytes(&self, index: u32) -> Result<Vec<u8>> {
        if self.is_collection() {
            crate::sfnt::extract_face(&self.data, index)
        } else {
            Ok(self.data.clone())
        }
    }
}

fn file_stem(p: &Path) -> String {
    p.file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "font".into())
}

/// Pick the best name record: Windows/Unicode English first, then any Unicode, then Mac Roman.
fn best_name(face: &Face, ids: &[u16]) -> Option<String> {
    for &id in ids {
        let mut candidates: Vec<(u8, String)> = Vec::new();
        for n in face.names() {
            if n.name_id != id {
                continue;
            }
            let rank = match (n.platform_id, n.language_id) {
                (PlatformId::Windows, 0x0409) => 0,
                (PlatformId::Unicode, _) => 1,
                (PlatformId::Windows, _) => 2,
                (PlatformId::Macintosh, 0) => 3,
                _ => 4,
            };
            let text = if let Some(s) = n.to_string() {
                s
            } else if n.platform_id == PlatformId::Macintosh && n.encoding_id == 0 {
                // Mac Roman: ASCII-compatible; map high bytes as Latin-1 approximation.
                n.name.iter().map(|&b| b as char).collect()
            } else {
                continue;
            };
            let text = text.trim().to_string();
            if !text.is_empty() {
                candidates.push((rank, text));
            }
        }
        candidates.sort_by_key(|c| c.0);
        if let Some((_, s)) = candidates.into_iter().next() {
            return Some(s);
        }
    }
    None
}

/// All Unicode code points mapped to a non-zero glyph.
pub fn cmap_set(face: &Face) -> HashSet<u32> {
    let mut set = HashSet::new();
    if let Some(cmap) = face.tables().cmap {
        for sub in cmap.subtables {
            if !sub.is_unicode() {
                continue;
            }
            sub.codepoints(|cp| {
                if let Some(g) = sub.glyph_index(cp) {
                    if g.0 != 0 {
                        set.insert(cp);
                    }
                }
            });
        }
    }
    set
}

/// File extensions fontsnap treats as fonts.
pub fn is_font_path(p: &Path) -> bool {
    matches!(
        p.extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase())
            .as_deref(),
        Some("ttf" | "otf" | "ttc" | "otc")
    )
}

/// Human readable weight class name.
pub fn weight_name(w: u16) -> &'static str {
    match w {
        0..=149 => "Thin",
        150..=249 => "ExtraLight",
        250..=349 => "Light",
        350..=449 => "Regular",
        450..=549 => "Medium",
        550..=649 => "SemiBold",
        650..=749 => "Bold",
        750..=849 => "ExtraBold",
        _ => "Black",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn font_extension_detection() {
        assert!(is_font_path(Path::new("a/B.TTF")));
        assert!(is_font_path(Path::new("x.otc")));
        assert!(!is_font_path(Path::new("x.woff2")));
        assert!(!is_font_path(Path::new("ttf")));
        assert_eq!(weight_name(400), "Regular");
        assert_eq!(weight_name(700), "Bold");
    }
}

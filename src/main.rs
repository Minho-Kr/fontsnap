use anyhow::{bail, Context, Result};
use clap::{Parser, Subcommand};
use fontsnap::catalog::{duplicate_groups, find_fonts, mark_duplicates, DedupeItem};
use fontsnap::coverage::{bar, coverage_all, format_missing, script_by_id, SCRIPTS};
use fontsnap::fontinfo::{weight_name, FaceInfo, FontFile};
use fontsnap::html::{catalog_html, compare_html, specimen_html, CatalogCard};
use fontsnap::render::{draw_text, load_font, measure, vertical_ratios, Canvas, INK, WHITE};
use fontsnap::specimen::{compare_sheet, default_compare_texts, preview_text, specimen_sheet};
use fontsnap::json_str;
use std::path::{Path, PathBuf};

#[derive(Parser)]
#[command(name = "fontsnap", version, about = "See any font at a glance: specimen sheets, script coverage, compare and catalogs")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Show metadata and a short coverage summary
    Info {
        /// Font file (TTF/OTF/TTC). Use path#N to pick face N of a collection.
        font: String,
    },
    /// Script coverage report (Latin, Greek, Cyrillic, Hangul, Kana, CJK...)
    Coverage {
        font: String,
        /// List missing code points per script
        #[arg(long)]
        missing: bool,
        /// Only these scripts (ids: see `fontsnap scripts`)
        #[arg(long = "script")]
        scripts: Vec<String>,
        /// Machine-readable JSON output
        #[arg(long)]
        json: bool,
    },
    /// Render a specimen sheet (.png and/or .html, chosen by extension)
    Specimen {
        font: String,
        /// Output files; extension .png or .html (repeatable). Default: <name>-specimen.png
        #[arg(short, long)]
        output: Vec<PathBuf>,
        /// Extra sample text to show first (repeatable)
        #[arg(long)]
        text: Vec<String>,
        /// PNG width in pixels
        #[arg(long, default_value_t = 1400)]
        width: u32,
        /// Font for labels in the PNG (default: the specimen font itself)
        #[arg(long)]
        label_font: Option<String>,
    },
    /// Compare 2-4 fonts side by side on the same text (.png and/or .html)
    Compare {
        /// 2 to 4 font files
        #[arg(num_args = 2..=4, required = true)]
        fonts: Vec<String>,
        #[arg(short, long)]
        output: Vec<PathBuf>,
        /// Sample text (repeatable). Default: pangrams for scripts the fonts cover
        #[arg(long)]
        text: Vec<String>,
        /// Sample size in px (PNG)
        #[arg(long, default_value_t = 40.0)]
        size: f32,
        #[arg(long, default_value_t = 1400)]
        width: u32,
    },
    /// Scan a folder and build an HTML catalog with search, script filter and duplicate detection
    Catalog {
        dir: PathBuf,
        #[arg(short, long, default_value = "font-catalog.html")]
        output: PathBuf,
        /// Do not descend into subfolders
        #[arg(long)]
        no_recursive: bool,
        /// Also embed fonts (live editable previews) when a face is at most this many KB (0 = never)
        #[arg(long, default_value_t = 0)]
        embed_max_kb: u64,
        /// Skip rendered PNG previews (faster)
        #[arg(long)]
        no_previews: bool,
        /// Print duplicates as JSON instead of the summary
        #[arg(long)]
        json: bool,
    },
    /// List the script sets used in coverage reports
    Scripts,
}

/// Parse `path` or `path#index`.
fn parse_font_arg(s: &str) -> (PathBuf, u32) {
    if Path::new(s).exists() {
        return (PathBuf::from(s), 0);
    }
    if let Some((p, i)) = s.rsplit_once('#') {
        if let Ok(i) = i.parse() {
            return (PathBuf::from(p), i);
        }
    }
    (PathBuf::from(s), 0)
}

fn open(s: &str) -> Result<(FontFile, u32)> {
    let (p, i) = parse_font_arg(s);
    let f = FontFile::open(&p)?;
    if i >= f.face_count() {
        bail!("{} has {} face(s); index {} is out of range", p.display(), f.face_count(), i);
    }
    Ok((f, i))
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.cmd {
        Cmd::Info { font } => cmd_info(&font),
        Cmd::Coverage { font, missing, scripts, json } => cmd_coverage(&font, missing, &scripts, json),
        Cmd::Specimen { font, output, text, width, label_font } => {
            cmd_specimen(&font, output, &text, width, label_font.as_deref())
        }
        Cmd::Compare { fonts, output, text, size, width } => cmd_compare(&fonts, output, text, size, width),
        Cmd::Catalog { dir, output, no_recursive, embed_max_kb, no_previews, json } => {
            cmd_catalog(&dir, &output, !no_recursive, embed_max_kb, !no_previews, json)
        }
        Cmd::Scripts => {
            for s in SCRIPTS {
                println!("{:<9} {:<26} {:>6}  {}", s.id, s.name, s.total(), s.note);
            }
            Ok(())
        }
    }
}

fn cmd_info(font: &str) -> Result<()> {
    let (f, idx) = open(font)?;
    let info = f.face_info(idx)?;
    println!("{}", info.full_name);
    println!("  file        {} ({:.1} KB{})", info.path.display(), info.file_size as f64 / 1024.0,
        if f.is_collection() { format!(", face {} of {}", idx, f.face_count()) } else { String::new() });
    println!("  family      {}", info.family);
    println!("  style       {}", info.style);
    println!("  weight      {} ({})", info.weight, weight_name(info.weight));
    println!("  format      {}", info.format);
    println!("  version     {}", info.version);
    if !info.designer.is_empty() {
        println!("  designer    {}", info.designer);
    }
    println!("  glyphs      {}  (code points mapped: {})", info.glyph_count, info.cmap.len());
    println!("  units/em    {}", info.units_per_em);
    println!("  flags       {}{}{}", if info.italic { "italic " } else { "" }, if info.monospaced { "monospaced " } else { "" }, if info.variable { "variable" } else { "" });
    println!("  coverage");
    for c in coverage_all(&info.cmap) {
        if c.covered > 0 {
            println!("    {:<26} {:>6.1}%", c.name, c.percent());
        }
    }
    Ok(())
}

fn cmd_coverage(font: &str, missing: bool, only: &[String], json: bool) -> Result<()> {
    let (f, idx) = open(font)?;
    let info = f.face_info(idx)?;
    for s in only {
        if script_by_id(s).is_none() {
            bail!("unknown script '{s}' (run `fontsnap scripts`)");
        }
    }
    let cov: Vec<_> = coverage_all(&info.cmap)
        .into_iter()
        .filter(|c| only.is_empty() || only.iter().any(|o| o.eq_ignore_ascii_case(c.id)))
        .collect();
    if json {
        let items: Vec<String> = cov
            .iter()
            .map(|c| {
                let miss: Vec<String> = c.missing.iter().map(|(a, b)| format!("[{a},{b}]")).collect();
                format!(
                    "{{\"id\":{},\"name\":{},\"covered\":{},\"total\":{},\"percent\":{:.2},\"missing_ranges\":[{}]}}",
                    json_str(c.id), json_str(c.name), c.covered, c.total, c.percent(), miss.join(",")
                )
            })
            .collect();
        println!("{{\"font\":{},\"path\":{},\"scripts\":[{}]}}", json_str(&info.full_name), json_str(&info.path.display().to_string()), items.join(","));
        return Ok(());
    }
    println!("{} — script coverage\n", info.full_name);
    for c in &cov {
        println!("{:<26} {} {:>6.1}%  {:>5}/{:<5}", c.name, bar(c.percent(), 24), c.percent(), c.covered, c.total);
        if missing && c.missing_count() > 0 {
            println!("    missing: {}", format_missing(&c.missing, 40));
        }
    }
    println!("\nSets: CJK = {}", script_by_id("cjk").unwrap().note);
    Ok(())
}

fn split_outputs(outputs: &[PathBuf]) -> Result<(Vec<PathBuf>, Vec<PathBuf>)> {
    let mut png = Vec::new();
    let mut html = Vec::new();
    for o in outputs {
        match o.extension().and_then(|e| e.to_str()).map(|e| e.to_ascii_lowercase()).as_deref() {
            Some("png") => png.push(o.clone()),
            Some("html" | "htm") => html.push(o.clone()),
            _ => bail!("output {} must end in .png or .html", o.display()),
        }
    }
    Ok((png, html))
}

fn cmd_specimen(font: &str, output: Vec<PathBuf>, text: &[String], width: u32, label_font: Option<&str>) -> Result<()> {
    let (f, idx) = open(font)?;
    let info = f.face_info(idx)?;
    let outputs = if output.is_empty() {
        let stem = info.path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "font".into());
        vec![PathBuf::from(format!("{stem}-specimen.png"))]
    } else {
        output
    };
    let (pngs, htmls) = split_outputs(&outputs)?;
    let label_file = match label_font {
        Some(l) => Some(open(l)?),
        None => None,
    };
    if !pngs.is_empty() {
        let main = load_font(&f.data, idx)?;
        let mut fonts = vec![main];
        let mut label = 0;
        if let Some((lf, li)) = &label_file {
            fonts.push(load_font(&lf.data, *li)?);
            label = 1;
        } else if !info.cmap.contains(&('A' as u32)) {
            eprintln!("note: this font has no Latin letters; labels will show as boxes. Use --label-font to pick a label font.");
        }
        let sheet = specimen_sheet(fonts, label, &info, width.clamp(400, 8000), text);
        let canvas = sheet.render();
        for p in &pngs {
            canvas.save_png(p).with_context(|| format!("writing {}", p.display()))?;
            println!("wrote {} ({}x{})", p.display(), canvas.width, canvas.height);
        }
    }
    if !htmls.is_empty() {
        let bytes = f.face_bytes(idx)?;
        let page = specimen_html(&info, &bytes, text);
        for p in &htmls {
            std::fs::write(p, &page).with_context(|| format!("writing {}", p.display()))?;
            println!("wrote {} ({:.1} KB, font embedded as base64)", p.display(), page.len() as f64 / 1024.0);
        }
    }
    Ok(())
}

fn cmd_compare(fonts: &[String], output: Vec<PathBuf>, text: Vec<String>, size: f32, width: u32) -> Result<()> {
    let mut files = Vec::new();
    for s in fonts {
        files.push(open(s)?);
    }
    let infos: Vec<FaceInfo> = files.iter().map(|(f, i)| f.face_info(*i)).collect::<Result<_>>()?;
    let texts = if text.is_empty() { default_compare_texts(&infos) } else { text };
    let outputs = if output.is_empty() { vec![PathBuf::from("compare.png")] } else { output };
    let (pngs, htmls) = split_outputs(&outputs)?;
    if !pngs.is_empty() {
        let refs = files.iter().map(|(f, i)| load_font(&f.data, *i)).collect::<Result<Vec<_>>>()?;
        let canvas = compare_sheet(refs, &infos, &texts, size.clamp(6.0, 400.0), width.clamp(400, 8000)).render();
        for p in &pngs {
            canvas.save_png(p)?;
            println!("wrote {} ({}x{})", p.display(), canvas.width, canvas.height);
        }
    }
    if !htmls.is_empty() {
        let faces = files.iter().map(|(f, i)| f.face_bytes(*i)).collect::<Result<Vec<_>>>()?;
        let page = compare_html(&infos, &faces, &texts);
        for p in &htmls {
            std::fs::write(p, &page)?;
            println!("wrote {} ({:.1} KB)", p.display(), page.len() as f64 / 1024.0);
        }
    }
    // Console summary.
    println!();
    for info in &infos {
        let cov = coverage_all(&info.cmap);
        let summary: Vec<String> = cov.iter().filter(|c| c.covered > 0).map(|c| format!("{} {:.0}%", c.id, c.percent())).collect();
        println!("{:<36} {}", info.full_name, summary.join("  "));
    }
    Ok(())
}

/// Render a one-line preview PNG of a face.
fn preview_png(data: &[u8], idx: u32, text: &str) -> Option<Vec<u8>> {
    let font = load_font(data, idx).ok()?;
    let px = 34.0;
    let (a, d) = vertical_ratios(&font);
    let w = 640u32;
    let h = ((a + d) * px + 16.0).ceil() as u32;
    let mut c = Canvas::new(w, h, WHITE);
    let _ = measure(&font, text, px);
    draw_text(&mut c, &font, text, 8.0, 8.0 + a * px, px, INK, w as f32 - 8.0);
    c.encode_png().ok()
}

fn cmd_catalog(dir: &Path, output: &Path, recursive: bool, embed_max_kb: u64, previews: bool, json: bool) -> Result<()> {
    if !dir.is_dir() {
        bail!("{} is not a folder", dir.display());
    }
    let paths = find_fonts(dir, recursive);
    eprintln!("scanning {} font files in {}", paths.len(), dir.display());
    let mut infos: Vec<FaceInfo> = Vec::new();
    let mut cards: Vec<CatalogCard> = Vec::new();
    let mut errors = 0;
    for p in &paths {
        let f = match FontFile::open(p) {
            Ok(f) => f,
            Err(_) => {
                errors += 1;
                continue;
            }
        };
        for idx in 0..f.face_count() {
            let info = match f.face_info(idx) {
                Ok(i) => i,
                Err(e) => {
                    eprintln!("skip: {e}");
                    errors += 1;
                    continue;
                }
            };
            let cov = coverage_all(&info.cmap);
            let preview = if previews { preview_png(&f.data, idx, &preview_text(&cov)) } else { None };
            let embedded = if embed_max_kb > 0 {
                f.face_bytes(idx).ok().filter(|b| (b.len() as u64) <= embed_max_kb * 1024)
            } else {
                None
            };
            let rel = p.strip_prefix(dir).unwrap_or(p).display().to_string();
            let label = if f.is_collection() { format!("{rel}#{idx}") } else { rel };
            cards.push(CatalogCard {
                info_name: info.full_name.clone(),
                family: info.family.clone(),
                style: info.style.clone(),
                path: label,
                glyphs: info.glyph_count,
                coverage: cov.iter().map(|c| (c.id, c.percent())).collect(),
                preview_png: preview,
                embedded_face: embedded,
                duplicate_of: None,
            });
            infos.push(info);
        }
    }
    let items: Vec<DedupeItem> = infos
        .iter()
        .zip(&cards)
        .map(|(i, c)| DedupeItem { family: i.family.clone(), style: i.style.clone(), codepoints: i.cmap.len(), path: c.path.clone() })
        .collect();
    let marks = mark_duplicates(&items);
    for (i, m) in marks.iter().enumerate() {
        if let Some(p) = m {
            cards[i].duplicate_of = Some(cards[*p].path.clone());
        }
    }
    let groups = duplicate_groups(&items);
    let group_paths: Vec<Vec<String>> = groups.iter().map(|g| g.iter().map(|&i| format!("{} — {}", cards[i].info_name, cards[i].path)).collect()).collect();
    let page = catalog_html(&dir.display().to_string(), &cards, &group_paths);
    std::fs::write(output, &page).with_context(|| format!("writing {}", output.display()))?;
    if json {
        let gs: Vec<String> = groups
            .iter()
            .map(|g| format!("[{}]", g.iter().map(|&i| json_str(&cards[i].path)).collect::<Vec<_>>().join(",")))
            .collect();
        println!("{{\"faces\":{},\"duplicate_groups\":[{}]}}", cards.len(), gs.join(","));
    } else {
        println!("wrote {} ({} faces from {} files, {:.1} KB)", output.display(), cards.len(), paths.len(), page.len() as f64 / 1024.0);
        if errors > 0 {
            println!("{errors} file(s)/face(s) could not be read");
        }
        if groups.is_empty() {
            println!("no duplicates (same family + style)");
        } else {
            println!("{} duplicate group(s) (same family + style; first = kept, most code points):", groups.len());
            for g in &group_paths {
                println!("  - {}", g.join("\n    "));
            }
        }
    }
    Ok(())
}

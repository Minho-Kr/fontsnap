//! HTML output: specimen, compare and catalog pages with base64-embedded fonts.

use crate::coverage::{coverage_all, format_missing, Coverage};
use crate::fontinfo::FaceInfo;
use crate::specimen::{meta_line, sentence_for, shown_scripts, waterfall_sample, DIGITS, LOWER, PUNCT, UPPER};
use base64::Engine;

/// Escape text for HTML element content and attribute values.
pub fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            '\'' => o.push_str("&#39;"),
            _ => o.push(c),
        }
    }
    o
}

/// MIME type and CSS format() hint for sfnt bytes.
pub fn font_kind(bytes: &[u8]) -> (&'static str, &'static str) {
    if bytes.starts_with(b"OTTO") {
        ("font/otf", "opentype")
    } else {
        ("font/ttf", "truetype")
    }
}

/// A CSS @font-face rule embedding `bytes` as base64 under `family`.
pub fn font_face_css(family: &str, bytes: &[u8]) -> String {
    let (mime, fmt) = font_kind(bytes);
    let b64 = base64::engine::general_purpose::STANDARD.encode(bytes);
    format!(
        "@font-face{{font-family:\"{}\";src:url(data:{mime};base64,{b64}) format(\"{fmt}\");font-display:block;}}\n",
        family.replace('"', "")
    )
}

/// `data:image/png;base64,...` URI.
pub fn png_data_uri(png: &[u8]) -> String {
    format!(
        "data:image/png;base64,{}",
        base64::engine::general_purpose::STANDARD.encode(png)
    )
}

const BASE_CSS: &str = r#"
:root{--ink:#16161e;--gray:#70707c;--light:#e4e4ea;--accent:#2563eb;--bg:#fafafa}
*{box-sizing:border-box}body{margin:0;background:var(--bg);color:var(--ink);font:15px/1.5 system-ui,-apple-system,"Segoe UI",sans-serif}
main{max-width:1180px;margin:0 auto;padding:32px}
h1{font-size:52px;margin:0 0 4px;line-height:1.1;word-break:break-word}
.meta{color:var(--gray);font-size:14px}
h2{font:600 12px system-ui,sans-serif;letter-spacing:.08em;text-transform:uppercase;color:var(--accent);margin:32px 0 8px}
.big{font-size:44px;line-height:1.25;word-break:break-word}
.mid{font-size:26px;line-height:1.45}
.wf{display:flex;align-items:baseline;gap:16px;white-space:nowrap;overflow:hidden}
.wf span.s{color:var(--gray);font:12px system-ui,sans-serif;width:40px;flex:none;text-align:right}
table{border-collapse:collapse;width:100%}td,th{padding:6px 8px;border-bottom:1px solid var(--light);text-align:left;vertical-align:top}
.bar{background:var(--light);height:10px;width:220px;border-radius:5px;overflow:hidden}.bar i{display:block;height:100%}
.ok{background:#16a34a}.mid-c{background:#d97706}.low{background:#dc2626}
details{font-size:12px;color:var(--gray)}
.tester{border:1px dashed var(--light);background:#fff;padding:12px;border-radius:8px;outline:none;min-height:60px}
.controls{display:flex;gap:16px;align-items:center;flex-wrap:wrap;margin:8px 0;font-size:13px;color:var(--gray)}
.grid{display:flex;flex-wrap:wrap;gap:2px}.grid span{width:44px;height:52px;display:flex;flex-direction:column;align-items:center;justify-content:center;background:#fff;border:1px solid var(--light);font-size:22px}
.grid small{font:9px system-ui,sans-serif;color:var(--gray)}
footer{margin-top:40px;color:var(--gray);font-size:12px}
"#;

fn bar_class(p: f64) -> &'static str {
    if p >= 99.99 {
        "ok"
    } else if p >= 50.0 {
        "mid-c"
    } else {
        "low"
    }
}

fn coverage_table(cov: &[Coverage], with_missing: bool) -> String {
    let mut s = String::from("<table><tr><th>Script</th><th>Coverage</th><th></th><th>Range</th></tr>");
    for c in cov {
        let script = crate::coverage::script_by_id(c.id).unwrap();
        s.push_str(&format!(
            "<tr><td>{}</td><td><div class=bar><i class={} style=\"width:{:.1}%\"></i></div></td><td>{:.1}% ({}/{})</td><td><span class=meta>{}</span>",
            esc(c.name), bar_class(c.percent()), c.percent(), c.percent(), c.covered, c.total, esc(script.note)
        ));
        if with_missing && !c.missing.is_empty() && c.covered > 0 {
            s.push_str(&format!(
                "<details><summary>{} missing</summary>{}</details>",
                c.missing_count(),
                esc(&format_missing(&c.missing, 200))
            ));
        }
        s.push_str("</td></tr>");
    }
    s.push_str("</table>");
    s
}

const TESTER_JS: &str = r#"<script>
document.querySelectorAll('[data-size-for]').forEach(function(r){
  r.addEventListener('input',function(){document.querySelectorAll(r.dataset.sizeFor).forEach(function(e){e.style.fontSize=r.value+'px'});});
});
</script>"#;

/// Full HTML specimen for one face. `face_bytes` is the standalone face to embed.
pub fn specimen_html(info: &FaceInfo, face_bytes: &[u8], custom: &[String]) -> String {
    let cov = coverage_all(&info.cmap);
    let fam = "fsSpecimen";
    let mut h = String::new();
    h.push_str("<!DOCTYPE html><html lang=en><head><meta charset=utf-8><meta name=viewport content=\"width=device-width,initial-scale=1\">");
    h.push_str(&format!("<title>{} — fontsnap specimen</title><style>", esc(&info.full_name)));
    h.push_str(&font_face_css(fam, face_bytes));
    h.push_str(BASE_CSS);
    h.push_str(&format!(".f{{font-family:\"{fam}\",\"Adobe NotDef\",monospace}}</style></head><body><main>"));
    h.push_str(&format!("<h1 class=f>{}</h1>", esc(&info.full_name)));
    h.push_str(&format!("<div class=\"meta f\">{}</div>", esc(&meta_line(info))));
    h.push_str(&format!("<div class=meta>{}</div>", esc(&info.path.display().to_string())));
    let first = custom.first().map(|s| s.as_str()).unwrap_or("Type here to try the font…");
    h.push_str("<h2>Try it</h2><div class=controls><label>Size <input type=range min=8 max=160 value=40 data-size-for=\"#tester\"></label></div>");
    h.push_str(&format!("<div id=tester class=\"tester f\" contenteditable=true style=\"font-size:40px\">{}</div>", esc(first)));
    for t in custom.iter().skip(1) {
        h.push_str(&format!("<p class=\"f mid\">{}</p>", esc(t)));
    }
    let latin_ok = cov.iter().any(|c| c.id == "latin" && c.percent() >= 50.0);
    if latin_ok {
        for (title, text) in [("Uppercase", UPPER), ("Lowercase", LOWER), ("Digits & currency", DIGITS), ("Punctuation", PUNCT)] {
            h.push_str(&format!("<h2>{}</h2><div class=\"f big\">{}</div>", title, esc(text)));
        }
    }
    let scripts = shown_scripts(&cov, 50.0);
    if !scripts.is_empty() {
        h.push_str("<h2>Sample sentences</h2>");
        for id in scripts {
            if let Some(s) = sentence_for(id) {
                h.push_str(&format!("<p class=\"f mid\">{}</p>", esc(s)));
            }
        }
    }
    h.push_str("<h2>Waterfall (px)</h2>");
    let sample = waterfall_sample(&cov);
    for px in crate::render::WATERFALL_SIZES {
        h.push_str(&format!(
            "<div class=wf><span class=s>{}</span><span class=f style=\"font-size:{}px\">{}</span></div>",
            *px as u32, px, esc(&sample)
        ));
    }
    h.push_str("<h2>Script coverage</h2>");
    h.push_str(&coverage_table(&cov, true));
    // Glyph grid of mapped characters (capped).
    let mut cps: Vec<u32> = info.cmap.iter().copied().filter(|&c| c > 0x20).collect();
    cps.sort_unstable();
    let cap = 3000;
    h.push_str(&format!(
        "<h2>Character map</h2><details><summary>{} mapped code points{}</summary><div class=grid>",
        cps.len(),
        if cps.len() > cap { format!(" (first {cap} shown)") } else { String::new() }
    ));
    for cp in cps.iter().take(cap) {
        if let Some(ch) = char::from_u32(*cp) {
            if ch.is_control() {
                continue;
            }
            h.push_str(&format!("<span><b class=f style=font-weight:normal>{}</b><small>{:04X}</small></span>", esc(&ch.to_string()), cp));
        }
    }
    h.push_str("</div></details>");
    h.push_str("<footer>Generated by fontsnap. The font is embedded in this file as base64; check the font's license before sharing.</footer>");
    h.push_str("</main>");
    h.push_str(TESTER_JS);
    h.push_str("</body></html>\n");
    h
}

/// Side-by-side compare page for 2-4 faces.
pub fn compare_html(infos: &[FaceInfo], faces: &[Vec<u8>], texts: &[String]) -> String {
    let mut h = String::new();
    h.push_str("<!DOCTYPE html><html lang=en><head><meta charset=utf-8><meta name=viewport content=\"width=device-width,initial-scale=1\"><title>fontsnap compare</title><style>");
    for (i, b) in faces.iter().enumerate() {
        h.push_str(&font_face_css(&format!("fsCmp{i}"), b));
        h.push_str(&format!(".f{i}{{font-family:\"fsCmp{i}\",monospace}}\n"));
    }
    h.push_str(BASE_CSS);
    h.push_str(&format!(
        ".cols{{display:grid;grid-template-columns:repeat({},1fr);gap:16px}}.col{{background:#fff;border:1px solid var(--light);border-radius:8px;padding:12px;overflow:hidden}}.col .t{{font-size:36px;line-height:1.3;word-break:break-word}}",
        infos.len()
    ));
    h.push_str("</style></head><body><main><h1 style=\"font-size:32px\">Font comparison</h1>");
    h.push_str("<div class=controls><label>Your text <input id=src size=50 placeholder=\"Type to replace every sample\"></label><label>Size <input type=range min=8 max=120 value=36 data-size-for=\".t\"></label></div>");
    for text in texts {
        h.push_str("<div class=cols>");
        for (i, info) in infos.iter().enumerate() {
            h.push_str(&format!(
                "<div class=col><div class=\"meta f{i}\">{}</div><div class=\"t f{i}\" data-orig=\"{}\">{}</div></div>",
                esc(&info.full_name), esc(text), esc(text)
            ));
        }
        h.push_str("</div><br>");
    }
    h.push_str("<h2>Details</h2><table><tr><th></th>");
    for (i, info) in infos.iter().enumerate() {
        h.push_str(&format!("<th class=f{i}>{}</th>", esc(&info.full_name)));
    }
    h.push_str("</tr>");
    type RowFn = Box<dyn Fn(&FaceInfo) -> String>;
    let rows: [(&str, RowFn); 5] = [
        ("Family / style", Box::new(|i: &FaceInfo| format!("{} / {}", i.family, i.style))),
        ("Glyphs", Box::new(|i: &FaceInfo| i.glyph_count.to_string())),
        ("Code points", Box::new(|i: &FaceInfo| i.cmap.len().to_string())),
        ("Weight", Box::new(|i: &FaceInfo| i.weight.to_string())),
        ("File size", Box::new(|i: &FaceInfo| format!("{:.1} KB", i.file_size as f64 / 1024.0))),
    ];
    for (label, f) in rows.iter() {
        h.push_str(&format!("<tr><td>{label}</td>"));
        for info in infos {
            h.push_str(&format!("<td>{}</td>", esc(&f(info))));
        }
        h.push_str("</tr>");
    }
    let covs: Vec<Vec<Coverage>> = infos.iter().map(|i| coverage_all(&i.cmap)).collect();
    for (si, s) in crate::coverage::SCRIPTS.iter().enumerate() {
        h.push_str(&format!("<tr><td>{}</td>", esc(s.name)));
        let best = covs.iter().map(|c| c[si].covered).max().unwrap_or(0);
        for c in &covs {
            let p = c[si].percent();
            let star = if c[si].covered == best && best > 0 { " ★" } else { "" };
            h.push_str(&format!("<td><div class=bar><i class={} style=\"width:{:.1}%\"></i></div>{:.1}%{}</td>", bar_class(p), p, p, star));
        }
        h.push_str("</tr>");
    }
    h.push_str("</table><footer>Generated by fontsnap. ★ = best coverage for that script.</footer></main>");
    h.push_str(TESTER_JS);
    h.push_str(r#"<script>document.getElementById('src').addEventListener('input',function(e){var v=e.target.value;document.querySelectorAll('.t').forEach(function(t){t.textContent=v||t.dataset.orig;});});</script>"#);
    h.push_str("</body></html>\n");
    h
}

/// One card in the catalog page.
pub struct CatalogCard {
    pub info_name: String,
    pub family: String,
    pub style: String,
    pub path: String,
    pub glyphs: u16,
    pub coverage: Vec<(&'static str, f64)>,
    pub preview_png: Option<Vec<u8>>,
    pub embedded_face: Option<Vec<u8>>,
    pub duplicate_of: Option<String>,
}

/// Catalog page with search, script filter and duplicate toggle.
pub fn catalog_html(title: &str, cards: &[CatalogCard], dup_groups: &[Vec<String>]) -> String {
    let mut h = String::new();
    h.push_str("<!DOCTYPE html><html lang=en><head><meta charset=utf-8><meta name=viewport content=\"width=device-width,initial-scale=1\">");
    h.push_str(&format!("<title>{} — fontsnap catalog</title><style>", esc(title)));
    for (i, c) in cards.iter().enumerate() {
        if let Some(b) = &c.embedded_face {
            h.push_str(&font_face_css(&format!("fsCat{i}"), b));
        }
    }
    h.push_str(BASE_CSS);
    h.push_str(".cards{display:grid;grid-template-columns:repeat(auto-fill,minmax(340px,1fr));gap:12px}.card{background:#fff;border:1px solid var(--light);border-radius:8px;padding:12px}.card img{max-width:100%;display:block;margin:6px 0}.card .live{font-size:28px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}.badge{display:inline-block;font-size:11px;padding:1px 6px;border-radius:9px;background:#eef2ff;color:#3730a3;margin:2px 2px 0 0}.dup{background:#fef3c7;color:#92400e}.card.hidden{display:none}");
    h.push_str("</style></head><body><main>");
    h.push_str(&format!("<h1 style=\"font-size:32px\">Font catalog</h1><div class=meta>{} · {} faces · {} duplicate groups</div>", esc(title), cards.len(), dup_groups.len()));
    h.push_str("<div class=controls><input id=q placeholder=\"Search name or path\" size=30><label>Script <select id=script><option value=\"\">any</option>");
    for s in crate::coverage::SCRIPTS {
        h.push_str(&format!("<option value={}>{}</option>", s.id, esc(s.name)));
    }
    h.push_str("</select></label><label>min <input id=minp type=range min=1 max=100 value=90> <span id=minv>90</span>%</label><label><input id=hidedup type=checkbox> hide duplicates</label><span id=count></span></div>");
    h.push_str("<div class=cards>");
    for (i, c) in cards.iter().enumerate() {
        let cov_attr: Vec<String> = c.coverage.iter().map(|(id, p)| format!("{id}:{p:.1}")).collect();
        h.push_str(&format!(
            "<div class=card data-name=\"{}\" data-cov=\"{}\" data-dup=\"{}\"><b>{}</b><div class=meta>{} · {} glyphs</div>",
            esc(&format!("{} {} {}", c.info_name, c.family, c.path).to_lowercase()),
            cov_attr.join(","),
            if c.duplicate_of.is_some() { 1 } else { 0 },
            esc(&c.info_name),
            esc(&c.style),
            c.glyphs
        ));
        if let Some(png) = &c.preview_png {
            h.push_str(&format!("<img alt=\"preview\" src=\"{}\">", png_data_uri(png)));
        }
        if c.embedded_face.is_some() {
            h.push_str(&format!("<div class=live style=\"font-family:fsCat{i}\" contenteditable=true>Aa Bb 가나 123</div>"));
        }
        for (id, p) in &c.coverage {
            if *p >= 50.0 {
                h.push_str(&format!("<span class=badge>{} {:.0}%</span>", id, p));
            }
        }
        if let Some(d) = &c.duplicate_of {
            h.push_str(&format!("<span class=\"badge dup\">duplicate of {}</span>", esc(d)));
        }
        h.push_str(&format!("<div class=meta style=\"font-size:11px;word-break:break-all\">{}</div></div>", esc(&c.path)));
    }
    h.push_str("</div>");
    if !dup_groups.is_empty() {
        h.push_str("<h2>Duplicates (same family + style)</h2><ul>");
        for g in dup_groups {
            h.push_str("<li>");
            h.push_str(&g.iter().map(|p| esc(p)).collect::<Vec<_>>().join("<br>"));
            h.push_str("</li>");
        }
        h.push_str("</ul>");
    }
    h.push_str("<footer>Generated by fontsnap.</footer></main>");
    h.push_str(r#"<script>
var q=document.getElementById('q'),sc=document.getElementById('script'),mp=document.getElementById('minp'),hd=document.getElementById('hidedup');
function apply(){var t=q.value.toLowerCase(),s=sc.value,m=+mp.value,n=0;document.getElementById('minv').textContent=m;
document.querySelectorAll('.card').forEach(function(c){var ok=!t||c.dataset.name.indexOf(t)>=0;
if(ok&&s){var p=0;c.dataset.cov.split(',').forEach(function(kv){var a=kv.split(':');if(a[0]===s)p=+a[1];});ok=p>=m;}
if(ok&&hd.checked&&c.dataset.dup==='1')ok=false;c.classList.toggle('hidden',!ok);if(ok)n++;});
document.getElementById('count').textContent=n+' shown';}
[q,sc,mp,hd].forEach(function(e){e.addEventListener('input',apply);e.addEventListener('change',apply);});apply();
</script></body></html>
"#);
    h
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_embed_roundtrip() {
        let bytes = b"\x00\x01\x00\x00fake-ttf-data\xff";
        let css = font_face_css("My\"Font", bytes);
        assert!(css.contains("font-family:\"MyFont\""));
        assert!(css.contains("format(\"truetype\")"));
        let start = css.find("base64,").unwrap() + 7;
        let end = css[start..].find(')').unwrap() + start;
        let decoded = base64::engine::general_purpose::STANDARD.decode(&css[start..end]).unwrap();
        assert_eq!(decoded, bytes);
        let otf = font_face_css("x", b"OTTOabc");
        assert!(otf.contains("data:font/otf;base64,") && otf.contains("format(\"opentype\")"));
    }

    #[test]
    fn escaping() {
        assert_eq!(esc("<a href=\"x\">&'"), "&lt;a href=&quot;x&quot;&gt;&amp;&#39;");
    }
}

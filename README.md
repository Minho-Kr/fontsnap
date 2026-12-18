[English](README.md) · [한국어](README.ko.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

# fontsnap — see any font at a glance: specimen sheets and language coverage

fontsnap is a fast, single-binary CLI that turns any TTF, OTF or TTC font into a specimen sheet (PNG and self-contained HTML), tells you exactly which languages it can set (including all 11,172 Hangul syllables and the core CJK ideograph block), compares fonts side by side, and builds a searchable catalog of a whole font folder with duplicate detection.

## Killer features

- **Script coverage report** — percentage and missing-glyph listing for Latin, Latin-1, Latin Extended-A/B, Greek, Cyrillic, Hangul Syllables (all 11,172), Hangul Jamo, Hiragana, Katakana and CJK ideographs. The CJK set is defined as the Unicode 1.1 core block U+4E00–U+9FA5 (20,902 ideographs); run `fontsnap scripts` to see every range. Missing code points are compressed into ranges (`U+0179–U+01CD (85)`). JSON output for scripts and CI.
- **Side-by-side compare of 2–4 fonts** on the same text, as PNG and HTML. Default texts are picked automatically from the scripts where the fonts differ most, so missing glyphs (tofu boxes) jump out. The HTML version has a shared live text box, a size slider and a coverage table that stars the best font per script.
- **Folder catalog** — scans a folder (recursively) and writes one HTML page with a rendered preview of every face, search, a script filter with a minimum-coverage slider, and duplicate detection by family + style (Regular/Book/Normal are treated as the same style; the face with the most code points is kept as the primary).

## Features

- Reads TTF, OTF and TTC/OTC collections (`font.ttc#1` picks face 1).
- PNG specimen: name, metadata, uppercase, lowercase, digits & currency, punctuation, sample sentences for every well-covered script, a waterfall from 10 to 72 px, and coverage bars. Labels are drawn with the font itself (or `--label-font`).
- HTML specimen: the font is embedded as base64 `@font-face` (collection faces are split out into a standalone font, because browsers don't load `.ttc`), with an editable tester, size slider, waterfall, coverage table with missing ranges, and a character map.
- `info` for metadata: family, style, weight class, version, designer, glyph count, units per em, monospaced/variable flags.
- No network, no telemetry. Pure Rust (ttf-parser, ab_glyph, png).

## Install

```
cargo build --release
```

The binary is `target/release/fontsnap` (`fontsnap.exe` on Windows).

## Usage

```
fontsnap info DejaVuSans.ttf
fontsnap coverage wqy-zenhei.ttc --missing
fontsnap coverage Inter-Regular.otf --script hangul --script latin --json
fontsnap specimen DejaVuSans.ttf -o dejavu.png -o dejavu.html
fontsnap specimen "wqy-zenhei.ttc#0" -o wqy.png --text "글꼴 미리보기 Font preview 123"
fontsnap compare DejaVuSans.ttf LiberationSerif-Regular.ttf "wqy-zenhei.ttc#0" Inter-Regular.otf -o cmp.png -o cmp.html
fontsnap catalog /usr/share/fonts -o fonts.html
fontsnap catalog ./my-fonts -o fonts.html --embed-max-kb 2048   # also embed small fonts for live typing
fontsnap scripts
```

Sample output:

```
$ fontsnap coverage wqy-zenhei.ttc --missing
WenQuanYi Zen Hei — script coverage

Latin (Basic)              ████████████████████████  100.0%     95/95
Latin-1 Supplement         ████████████████████████   99.0%     95/96
    missing: U+00A0
Latin Extended-A/B         ███░░░░░░░░░░░░░░░░░░░░░   11.0%     37/336
    missing: U+0100 'Ā', U+0102–U+0110 (15), U+0112 'Ē', ...
Greek                      ████████████████████████  100.0%     69/69
Cyrillic                   ███████████████████████░   95.8%     92/96
    missing: U+0400 'Ѐ', U+040D 'Ѝ', U+0450 'ѐ', U+045D 'ѝ'
Hangul Syllables           ████████████████████████  100.0%  11172/11172
Hangul Jamo                ████████████████░░░░░░░░   68.6%    240/350
Hiragana                   ████████████████████████  100.0%     86/86
Katakana                   ████████████████████████  100.0%     92/92
CJK Ideographs (URO 1.1)   ████████████████████████  100.0%  20902/20902

$ fontsnap catalog /usr/share/fonts -o fonts.html
scanning 93 font files in /usr/share/fonts
wrote fonts.html (95 faces from 93 files, 1168.0 KB)
2 duplicate group(s) (same family + style; first = kept, most code points):
  - IPAGothic — opentype/ipafont-gothic/ipag.ttf
    IPAGothic — truetype/fonts-japanese-gothic.ttf
  ...
```

Notes: HTML specimens embed the whole font, so a large CJK font makes a large HTML file (a 17 MB TTC gives about 15 MB of HTML). Check a font's license before sharing a file that embeds it. Color bitmap fonts (emoji) are listed but their glyphs are not rasterized.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT) at your option. Unless you explicitly state otherwise, any contribution you submit for inclusion in this project, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.

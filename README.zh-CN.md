[English](README.md) · [한국어](README.ko.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

# fontsnap — 一眼看清任何字体：样张与语言覆盖率

fontsnap 是一个快速的单文件命令行工具，可以把任意 TTF、OTF 或 TTC 字体变成样张（PNG 和可独立打开的 HTML），准确告诉你它能显示哪些语言（包括全部 11,172 个韩文音节和 CJK 核心汉字区块），并排比较多款字体，还能为整个字体文件夹生成可搜索的目录并检测重复字体。

## 核心功能

- **文字系统覆盖率报告** — 针对拉丁、Latin-1、拉丁扩展 A/B、希腊、西里尔、韩文音节（全部 11,172 个）、韩文字母、平假名、片假名和 CJK 汉字，给出覆盖百分比和缺失字形列表。CJK 集合定义为 Unicode 1.1 核心区块 U+4E00–U+9FA5（20,902 个汉字）；运行 `fontsnap scripts` 可查看所有范围。缺失的码位会合并成区间显示（`U+0179–U+01CD (85)`），并支持 JSON 输出，便于脚本和 CI 使用。
- **2–4 款字体并排比较** — 用同一段文字生成 PNG 和 HTML。默认文本会自动从字体之间差异最大的文字系统中挑选，缺字（豆腐块）一目了然。HTML 版本带有共享的实时输入框、字号滑块，以及在每个文字系统中为最佳字体标星的覆盖率表。
- **文件夹目录** — 递归扫描文件夹，生成一个 HTML 页面，包含每个字体的渲染预览、搜索、带最低覆盖率滑块的文字系统筛选，以及按字族＋样式的重复检测。Regular/Book/Normal 视为同一样式，码位最多的字体保留为主条目。

## 功能

- 读取 TTF、OTF 和 TTC/OTC 字体集（用 `font.ttc#1` 选择第 1 个字体）。
- PNG 样张：名称、元数据、大写、小写、数字与货币符号、标点、所有覆盖良好的文字系统的例句、10–72px 字号瀑布，以及覆盖率条形图。标签使用字体本身绘制（也可用 `--label-font` 指定）。
- HTML 样张：字体以 base64 `@font-face` 内嵌（浏览器无法加载 `.ttc`，因此字体集会被拆分为独立字体），包含可编辑的试排区、字号滑块、字号瀑布、带缺失区间的覆盖率表和字符表。
- `info` 显示元数据：字族、样式、字重、版本、设计者、字形数、每 em 单位数、是否等宽/可变字体。
- 无网络访问、无遥测。纯 Rust 实现（ttf-parser、ab_glyph、png）。

## 安装

```
cargo build --release
```

可执行文件位于 `target/release/fontsnap`（Windows 上为 `fontsnap.exe`）。

## 用法

```
fontsnap info DejaVuSans.ttf
fontsnap coverage wqy-zenhei.ttc --missing
fontsnap coverage Inter-Regular.otf --script hangul --script latin --json
fontsnap specimen DejaVuSans.ttf -o dejavu.png -o dejavu.html
fontsnap specimen "wqy-zenhei.ttc#0" -o wqy.png --text "글꼴 미리보기 Font preview 123"
fontsnap compare DejaVuSans.ttf LiberationSerif-Regular.ttf "wqy-zenhei.ttc#0" Inter-Regular.otf -o cmp.png -o cmp.html
fontsnap catalog /usr/share/fonts -o fonts.html
fontsnap catalog ./my-fonts -o fonts.html --embed-max-kb 2048   # 小字体会被内嵌，可直接输入试用
fontsnap scripts
```

输出示例：

```
$ fontsnap coverage wqy-zenhei.ttc --missing
WenQuanYi Zen Hei — script coverage

Latin (Basic)              ████████████████████████  100.0%     95/95
Latin Extended-A/B         ███░░░░░░░░░░░░░░░░░░░░░   11.0%     37/336
Hangul Syllables           ████████████████████████  100.0%  11172/11172
CJK Ideographs (URO 1.1)   ████████████████████████  100.0%  20902/20902

$ fontsnap catalog /usr/share/fonts -o fonts.html
scanning 93 font files in /usr/share/fonts
wrote fonts.html (95 faces from 93 files, 1168.0 KB)
2 duplicate group(s) (same family + style; first = kept, most code points):
  - IPAGothic — opentype/ipafont-gothic/ipag.ttf
    IPAGothic — truetype/fonts-japanese-gothic.ttf
```

注意：HTML 样张会内嵌整个字体，因此大型 CJK 字体会生成很大的 HTML（17MB 的 TTC 约生成 15MB 的 HTML）。分享内嵌字体的文件前，请先确认字体的许可协议。彩色位图字体（表情符号）会被列出，但其字形不会被光栅化。

## 许可

可任选 [Apache License 2.0](LICENSE-APACHE) 或 [MIT License](LICENSE-MIT) 使用。

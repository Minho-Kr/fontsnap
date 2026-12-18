[English](README.md) · [한국어](README.ko.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

# fontsnap — どんなフォントもひと目で：見本帳と言語カバー率

fontsnap は、TTF・OTF・TTC フォントを見本帳（PNG と単体で開ける HTML）に変換する高速なシングルバイナリ CLI です。フォントがどの言語を組めるか（ハングル音節 11,172 字すべてと CJK 統合漢字の基本ブロックを含む）を正確に示し、複数のフォントを並べて比較し、フォントフォルダ全体から検索可能なカタログを作って重複も検出します。

## 目玉機能

- **文字体系カバー率レポート** — ラテン、Latin-1、ラテン拡張 A/B、ギリシャ、キリル、ハングル音節（全 11,172 字）、ハングル字母、ひらがな、カタカナ、CJK 漢字について、カバー率と欠けているグリフの一覧を表示します。CJK の集合は Unicode 1.1 の基本ブロック U+4E00–U+9FA5（20,902 字）と定義しています。すべての範囲は `fontsnap scripts` で確認できます。欠けているコードポイントは範囲にまとめて表示し（`U+0179–U+01CD (85)`）、スクリプトや CI 向けに JSON 出力もできます。
- **2〜4 フォントの並列比較** — 同じテキストで PNG と HTML を出力します。既定のテキストはフォント間の差が最も大きい文字体系から自動で選ぶため、欠けたグリフ（豆腐）がすぐに分かります。HTML 版には共通のライブ入力欄、サイズスライダー、文字体系ごとに最良のフォントに星を付けるカバー率表があります。
- **フォルダカタログ** — フォルダを（サブフォルダまで）走査し、全フェイスのレンダリングプレビュー、検索、最低カバー率スライダー付きの文字体系フィルター、ファミリー＋スタイルによる重複検出を備えた HTML を 1 枚作ります。Regular/Book/Normal は同じスタイルとみなし、コードポイントが最も多いフェイスを代表として残します。

## 機能

- TTF、OTF、TTC/OTC コレクションに対応（`font.ttc#1` でフェイス 1 を選択）。
- PNG 見本：名前、メタデータ、大文字、小文字、数字と通貨記号、約物、十分にカバーされた全文字体系の例文、10〜72px のウォーターフォール、カバー率バー。ラベルはそのフォント自身で描画します（`--label-font` で変更可）。
- HTML 見本：フォントを base64 の `@font-face` として埋め込みます（ブラウザは `.ttc` を読み込めないため、コレクションは単体フォントに分割します）。編集できるテスター、サイズスライダー、ウォーターフォール、欠落範囲つきカバー率表、文字マップを含みます。
- `info` でメタデータを表示：ファミリー、スタイル、ウェイト、バージョン、デザイナー、グリフ数、UPM、等幅・可変フォントかどうか。
- ネットワーク通信やテレメトリはありません。純粋な Rust（ttf-parser、ab_glyph、png）です。

## インストール

```
cargo build --release
```

バイナリは `target/release/fontsnap`（Windows では `fontsnap.exe`）です。

## 使い方

```
fontsnap info DejaVuSans.ttf
fontsnap coverage wqy-zenhei.ttc --missing
fontsnap coverage Inter-Regular.otf --script hangul --script latin --json
fontsnap specimen DejaVuSans.ttf -o dejavu.png -o dejavu.html
fontsnap specimen "wqy-zenhei.ttc#0" -o wqy.png --text "글꼴 미리보기 Font preview 123"
fontsnap compare DejaVuSans.ttf LiberationSerif-Regular.ttf "wqy-zenhei.ttc#0" Inter-Regular.otf -o cmp.png -o cmp.html
fontsnap catalog /usr/share/fonts -o fonts.html
fontsnap catalog ./my-fonts -o fonts.html --embed-max-kb 2048   # 小さいフォントは埋め込んで実際に入力して試せます
fontsnap scripts
```

出力例：

```
$ fontsnap coverage wqy-zenhei.ttc --missing
WenQuanYi Zen Hei — script coverage

Latin (Basic)              ████████████████████████  100.0%     95/95
Latin Extended-A/B         ███░░░░░░░░░░░░░░░░░░░░░   11.0%     37/336
Hangul Syllables           ████████████████████████  100.0%  11172/11172
Hiragana                   ████████████████████████  100.0%     86/86
Katakana                   ████████████████████████  100.0%     92/92
CJK Ideographs (URO 1.1)   ████████████████████████  100.0%  20902/20902

$ fontsnap catalog /usr/share/fonts -o fonts.html
scanning 93 font files in /usr/share/fonts
wrote fonts.html (95 faces from 93 files, 1168.0 KB)
2 duplicate group(s) (same family + style; first = kept, most code points):
  - IPAGothic — opentype/ipafont-gothic/ipag.ttf
    IPAGothic — truetype/fonts-japanese-gothic.ttf
```

注意：HTML 見本はフォント全体を埋め込むため、大きな CJK フォントでは HTML も大きくなります（17MB の TTC で約 15MB）。フォントを埋め込んだファイルを共有する前に、フォントのライセンスを確認してください。カラービットマップフォント（絵文字）は一覧には出ますが、グリフはラスタライズされません。

## ライセンス

[Apache License 2.0](LICENSE-APACHE) または [MIT License](LICENSE-MIT) のいずれかを選んで利用できます。

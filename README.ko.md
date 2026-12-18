[English](README.md) · [한국어](README.ko.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

# fontsnap — 어떤 글꼴이든 한눈에: 견본 시트와 언어 지원 범위

fontsnap은 TTF, OTF, TTC 글꼴을 견본 시트(PNG와 단독 실행 HTML)로 바꿔 주는 빠른 단일 실행 파일 CLI예요. 글꼴이 어떤 언어를 표시할 수 있는지(한글 11,172자 전체와 핵심 CJK 한자 블록 포함) 정확히 알려 주고, 여러 글꼴을 나란히 비교하며, 글꼴 폴더 전체를 검색 가능한 카탈로그로 만들고 중복도 찾아 줘요.

## 핵심 기능

- **문자 체계 지원 범위 보고서** — 라틴, 라틴-1, 라틴 확장 A/B, 그리스, 키릴, 한글 음절(11,172자 전체), 한글 자모, 히라가나, 가타카나, CJK 한자에 대해 지원 비율과 빠진 글리프 목록을 보여 줘요. CJK 집합은 유니코드 1.1 핵심 블록 U+4E00–U+9FA5(한자 20,902자)로 정의했어요. 모든 범위는 `fontsnap scripts`로 확인할 수 있어요. 빠진 코드 포인트는 범위로 묶어서 보여 주고(`U+0179–U+01CD (85)`), 스크립트와 CI용 JSON 출력도 지원해요.
- **글꼴 2~4개 나란히 비교** — 같은 텍스트로 PNG와 HTML을 만들어요. 기본 텍스트는 글꼴 간 차이가 가장 큰 문자 체계에서 자동으로 골라서, 빠진 글리프(두부 상자)가 바로 눈에 띄어요. HTML 버전에는 공용 실시간 입력창, 크기 슬라이더, 문자 체계별로 가장 좋은 글꼴에 별표를 다는 지원 범위 표가 있어요.
- **폴더 카탈로그** — 폴더를 (하위 폴더까지) 훑어서 모든 글꼴의 렌더링 미리보기, 검색, 최소 지원 비율 슬라이더가 있는 문자 체계 필터, 패밀리+스타일 기준 중복 감지를 담은 HTML 한 장을 만들어요. Regular/Book/Normal은 같은 스타일로 보고, 코드 포인트가 가장 많은 글꼴을 대표로 남겨요.

## 기능

- TTF, OTF, TTC/OTC 컬렉션을 읽어요(`font.ttc#1`로 1번 글꼴 선택).
- PNG 견본: 이름, 메타데이터, 대문자, 소문자, 숫자와 통화 기호, 문장 부호, 잘 지원되는 모든 문자 체계의 예문, 10~72px 워터폴, 지원 범위 막대. 라벨은 글꼴 자체로 그려요(또는 `--label-font`).
- HTML 견본: 글꼴을 base64 `@font-face`로 내장해요. 브라우저가 `.ttc`를 읽지 못하기 때문에 컬렉션은 단독 글꼴로 분리해서 넣어요. 편집 가능한 테스트 영역, 크기 슬라이더, 워터폴, 빠진 범위가 포함된 지원 범위 표, 문자 지도를 담고 있어요.
- `info`로 메타데이터 확인: 패밀리, 스타일, 굵기 등급, 버전, 디자이너, 글리프 수, em당 단위, 고정폭/가변 글꼴 여부.
- 네트워크 사용과 원격 수집이 없어요. 순수 Rust(ttf-parser, ab_glyph, png)로 만들었어요.

## 설치

```
cargo build --release
```

실행 파일은 `target/release/fontsnap`이에요(Windows는 `fontsnap.exe`).

## 사용법

```
fontsnap info DejaVuSans.ttf
fontsnap coverage wqy-zenhei.ttc --missing
fontsnap coverage Inter-Regular.otf --script hangul --script latin --json
fontsnap specimen DejaVuSans.ttf -o dejavu.png -o dejavu.html
fontsnap specimen "wqy-zenhei.ttc#0" -o wqy.png --text "글꼴 미리보기 Font preview 123"
fontsnap compare DejaVuSans.ttf LiberationSerif-Regular.ttf "wqy-zenhei.ttc#0" Inter-Regular.otf -o cmp.png -o cmp.html
fontsnap catalog /usr/share/fonts -o fonts.html
fontsnap catalog ./my-fonts -o fonts.html --embed-max-kb 2048   # 작은 글꼴은 내장해서 직접 입력해 볼 수 있어요
fontsnap scripts
```

출력 예:

```
$ fontsnap coverage wqy-zenhei.ttc --missing
WenQuanYi Zen Hei — script coverage

Latin (Basic)              ████████████████████████  100.0%     95/95
Latin-1 Supplement         ████████████████████████   99.0%     95/96
    missing: U+00A0
Latin Extended-A/B         ███░░░░░░░░░░░░░░░░░░░░░   11.0%     37/336
Hangul Syllables           ████████████████████████  100.0%  11172/11172
Hangul Jamo                ████████████████░░░░░░░░   68.6%    240/350
CJK Ideographs (URO 1.1)   ████████████████████████  100.0%  20902/20902

$ fontsnap catalog /usr/share/fonts -o fonts.html
scanning 93 font files in /usr/share/fonts
wrote fonts.html (95 faces from 93 files, 1168.0 KB)
2 duplicate group(s) (same family + style; first = kept, most code points):
  - IPAGothic — opentype/ipafont-gothic/ipag.ttf
    IPAGothic — truetype/fonts-japanese-gothic.ttf
```

참고: HTML 견본에는 글꼴 전체가 들어가서 큰 CJK 글꼴은 HTML도 커져요(17MB TTC는 약 15MB HTML). 글꼴을 내장한 파일을 공유하기 전에 글꼴 라이선스를 꼭 확인해 주세요. 컬러 비트맵 글꼴(이모지)은 목록에는 나오지만 글리프는 래스터화하지 않아요.

## 라이선스

[Apache License 2.0](LICENSE-APACHE)과 [MIT 라이선스](LICENSE-MIT) 중 원하는 쪽을 골라 쓸 수 있어요.

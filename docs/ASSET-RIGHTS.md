# bFile Windows full-app asset rights ledger

Audit: 2026-12-27; branch `full-app`; source HEAD `57f871facbe1244640f0ea35d77a6c3eba92d1fe`.
Source/staging audit, not a legal opinion or release clearance. Historical audit did not byte-verify a Windows ZIP. The candidate replaces the four disputed window controls and must be reverified against its own new CI artifact. Revalidate the final archive, linked feature graph and any later changes.

## Release boundary and evidence

`portable/stage.py:stage()` copies tracked root files and crates/vendor/tools/.cargo into a disposable source tree. This is NOT the distribution boundary: `build.ps1` bundles only six mapped Windows PE files, .portable, notices, selected docs and generated metadata. Tests, examples and upstream artwork in the checkout are not automatically loose release files. `target/final-stage` points to `target/bf-h9krt_8v`; this is staged source, not proof of a produced Windows release. `target/meta.json` inventories 693 packages, including host/test/unused dependencies; it is not a final linked-asset manifest.

### Replaced artwork

The bFile Commander mark, bFileLook magnifier and bFile wordmark are b-tec's own artwork. The bolt is the outline from b-tec's site icon, maintained once in `crates/rf-ui/assets/btec-bolt.svg`. Run `python portable/draw.py` with Pillow 10.2 to reproduce the SVG masters, PNGs, ICOs, wordmark and static substitutes for the dormant updater assets. No external fonts or image links are used in the SVGs.

The portable stage maps the two ICOs to the main and Look Windows resources (IDs 1 and 2), their full and simplified SVGs to the corresponding marks, and the bFile PNG and wordmark to the main artwork. Each ICO contains individually drawn 16, 24, 32, 48, 64 and 256 pixel frames; 32 and below use simplified geometry. The About wordmark embeds the main mark and the README links to the packaged PNG. No startup splash is enabled.

`brand.rs:11–24` embeds replaced wordmark/small mark plus three brand fonts. PE RC/build resources embed the replaced ICOs. Trace compiled resource bytes against these staged replacements before shipment.

### Icons8 — attribution remains, legacy theme images removed

Upstream commit 587c8b4ce added the About link and noted adapted artwork, but also **deleted** all six menu PNGs (invert selection, redo, select all, select none, settings, undo). No windows-theme asset directory remains in v1.3.4. For Undo, rf-app/src/icons.rs selects the installed Segoe Fluent Icons or MDL2 glyph U+E7A7; the regular Undo2 SVG matches Lucide. No surviving Icons8 image was identified. The user-triggered link in settings_view.rs still points to https://icons8.com/icon/Ey9jEx96rxU0/undo. Do not restore the deleted PNGs without verifying the acquisition terms.

Primary publisher documentation retrieved: https://icons8.github.io/icons8-docs/web-app/licensing/ (200). Exact relevant terms: free icons require reference/link in appropriate product location; **“Desktop software - please put the link in the About dialog”**; it prefers a direct icon link. That page describes free PNG downloads up to 100×100 and SVG exceptions for Popular Icons/Logos; paid downloaded materials may be used after subscription subject to the paid agreement's restrictions. These are publisher docs, potentially older than current contractual terms. `https://icons8.com/license` and the exact Undo page returned 403; current icon format/style/license and acquisition date could not be verified. No purchase receipt or written transfer/redistribution grant was supplied or searched in private accounts.

Retain About attribution. If a binary audit reveals other adapted art, verify its exact license, format, size and acquisition date or replace it. Attribution alone does not clear all formats or grant ownership.

### All 283 SVGs in rf-ui/assets/icons

* 277 match [lucide-static 1.43.0](https://registry.npmjs.org/lucide-static/-/lucide-static-1.43.0.tgz), archive SHA256 13991ec616dc5efcc6302f9ded70e30dd49387d0665ccb26d92a93cff6f515da. Compared canonical XML after stripping whitespace, comments and the root CSS class. Two more, face-grinning.svg and paw-print.svg, match [Lucide source](https://github.com/lucide-icons/lucide/tree/d12716834ef2abe45c351e72f023ab69b6738fe2/icons) byte for byte. Keep combined ISC/MIT terms and copyrights.
* The four window-close, window-maximize, window-minimize and window-restore SVGs are original bFile geometry, not the former GPUI Kit files. Reproduce with python portable/window_icons.py --write; verify without --write. They use only local path/rectangle primitives, no external assets, fonts or references. They are supplied under the root MIT terms. The other 279 icons retain their existing Lucide/Feather notices.

Primary verification: https://lucide.dev/license (200), matching those ISC/MIT copyright and permission provisions. Retain the FULL combined notice, not only “Lucide ISC”. ISC requires copyright and permission notice in all copies; Feather MIT requires its copyright/permission notice with copies/substantial portions. No mandatory in-UI Lucide link was found in those terms. `build.ps1` already ships this file at `crates/rf-ui/assets/icons/LICENSE-LUCIDE`; preserve that path because the third-party notice links there.

### Fonts — seven embedded binaries

* `ui_font.rs:21–24`: InalSans Regular/Medium/SemiBold/Bold TTF. Local InalSans-OFL and THIRD-PARTY-NOTICES identify modified Cal Sans UI 1.500, Mark Davis (2025), renamed, converted outlines and hinted. Publisher https://raw.githubusercontent.com/calcom/sans-ui/main/OFL.txt (200) confirms OFL 1.1/copyright. Binary derivation and naming metadata were not independently reconstructed.
* `brand.rs:22–24`: BricolageGrotesque96pt-SemiBold.otf; BricolageGrotesque-Regular.otf; Doto-Black.ttf. Local fonts/OFL.txt includes both copyright statements and full OFL. Publisher sources https://raw.githubusercontent.com/ateliertriay/bricolage/main/OFL.txt and https://raw.githubusercontent.com/oliverlalan/Doto/main/OFL.txt (both 200) confirm 2022 Bricolage Project Authors and 2024 Doto Project Authors/OFL 1.1. Local notice says Doto instantiated at wght 900/ROND 0; this is a modification, not a basis for removing OFL.

Ship both full OFL notices/copyrights. Fonts remain OFL, may be embedded/bundled with software but not sold alone; preserve reserved-name constraints for modifications, avoid author endorsement claims. App MIT does not supersede font OFL. `build.ps1` already copies `*OFL.txt` (including OFL.txt) into bundle root. InalSans-README.txt records modification provenance.

### Emoji/text symbols

50 `.zlib` resources (list plus 49 language datasets) embedded via `assets/emoji/files.rs` and `emoji_panel/data.rs`; English-only UI is NOT English-only embedded emoji data. `scripts/emoji_data.py` derives Unicode emoji list/CLDR text from `.emoji/data`; exact upstream source snapshots are not pinned in the reviewed script. Glyphs use installed Windows **Segoe UI Emoji** (`emoji_panel/view.rs`), not a bundled Microsoft emoji font. Kaomoji/symbols are runtime text, not supplied bitmap emoji artwork.

https://www.unicode.org/license.txt (200) matches local Unicode License V3, copyright 1991–2026 Unicode, Inc. Include complete copyright/permission notice in data copies or associated documentation; no endorsement use of Unicode's name. `build.ps1` already ships unicode-license.txt. Confirm source snapshot provenance if regenerating; do not assume Microsoft font redistribution rights—none are needed for merely selecting the installed font, and no Microsoft font was found bundled here.

### Sounds / embedded code / dependencies

No app/UI shipped audio file found. `rf-player/tests/data/silent.mp3` is a test fixture, not a bundled sound; converters/player open user media. No protected music was fetched or reproduced in this audit. User-provided images, OS shell thumbnails/icons and installed fonts loaded at runtime are not app-owned distributable assets; do not extract/bundle them as release artwork without separate rights.

Shaders (e.g. rf-glass/glass.hlsl and generated DXBC) are compiled runtime assets governed by source-code licensing; not independently licensed pictures. Dependency images/fonts in package tests/examples/docs are not automatically shipped: GPUI svg_renderer font includes occur under cfg(test); fontdb/ttf-parser test fonts, resvg example images and flacenc test signal resources are not evidence of runtime payload. One positive runtime data include found: jxl 0.8.0 `src/util/dither.rs:14` embeds `dither_32x32.bin`; preserve jxl's applicable dependency notices/license as part of the separate dependency audit. This is a decoder data table, not a UI image/music work.

693-package metadata and sampled include scans do NOT prove all dependency generated tables/resources or native DLL/PE resources cleared. Complete the Windows target-specific license/notice audit and verify release ZIP contents; this asset audit is not a substitute. Avoid shipping tests/examples/source asset trees merely because stage.py copies them for compilation.

## Vendored source-only test fonts

The candidate source contains eight unmodified GPUI test/example font fixtures from rf-gpui commit 53f1ec86814bedabd8a926401a0db8a3b95e85cd under assets/fonts: four Lilex and four IBM Plex Sans faces. portable/gpui-test-assets.json pins every file and both original OFL notices. These satisfy literal includes when the vendored Windows clipboard test library compiles; they are not application UI fonts or loose runtime payload. Stage the tracked fixtures with the source, retain their OFL notices in source copies, and exclude this fixture directory from the portable bundle. The ordinary app font notices above are unchanged.

## Shipment checklist

Already copied by current build.ps1: root LICENSE; current/LICENSE; THIRD-PARTY-NOTICES.md; root InalSans-OFL.txt; root OFL.txt (brand fonts); root unicode-license.txt; crates/rf-ui/assets/icons/LICENSE-LUCIDE; generated DEPENDENCIES.txt (not by itself proof full license texts are included).

Also require InalSans-README.txt, both rights ledgers and the two vendored GPUI provenance records in the ZIP. GPUI code keeps its full Apache licence, distinct from the replaced window-control artwork. The ZIP gate checks the notice paths. No fabricated Icons8 license has been created.

## Asset identity evidence (SHA-256)

These identify reviewed inputs, not proof of ownership. All glyph filenames can be enumerated with `find crates/rf-ui/assets/icons -name '*.svg'`; aggregate below hashes sorted filename + content hash lines.

- `portable/bfile-small.svg` — `3edde2713d20902d78c2a5de207f70da49860c2bda2c9346830bea01e9a8b2f6`
- `portable/bfile.ico` — `c4ee48a19ef89d02f1f0f79071346a5e8fcb0a1a5d5a1ae8cc92f3d1f2d4b433`
- `portable/bfile.png` — `4b0eed93580ce33916cbff52c93174f8aece2426b037ce5fd4aa4af8634a076f`
- `portable/bfile.svg` — `33f00e42b949ef968687fcfc58ac8f1279117cb97748e8ff9bda4654bbd47609`
- `portable/look-small.svg` — `3dd997d0fffdc2fbb6841a26c9dd47377a3842a81f264d66400fb741ea9dd60f`
- `portable/look.ico` — `41bc69073de7cb709421d9dda009319288967217c3bb7888507253b5d1a078aa`
- `portable/look.png` — `cc9de79e2f2381a0f2b5819797a501a9eedc7043a6437b50ffe8d2b22833ac3f`
- `portable/look.svg` — `5bab7a9e4af015ace7c03d5c85b18dbcccf0db7bedbce06829849f3335c1911b`
- `portable/splash.gif` — `1149935da6275795f0c3770e2a9417331c9ba0a1b989f0e1978e796bead4c4eb`
- `portable/splash.webp` — `2c2c940193d8fbf486bfb527c3c8958d70507a4c62b29f1f63c257c415281b50`
- `portable/wordmark.svg` — `01a30a8206200463afa4ed51377e8b106bcf9a191852a54436c7284b7abf8056`
- `crates/rf-ui/assets/btec-bolt.svg` — `608bc964d278ab9f8e800e30ed1feb2ccea590021d5aa5d4d9ef17f575ad744d`
- `crates/rf-app/assets/fonts/BricolageGrotesque-Regular.otf` — `b6c80e9ac7da7ec5b0c34758b359dc027272861cd9438f689884d4d76a8cd66d`
- `crates/rf-app/assets/fonts/BricolageGrotesque96pt-SemiBold.otf` — `354796814dd88cb2ba4d24fd9fd80514d4af70795aeb029f1eed17da60f51796`
- `crates/rf-app/assets/fonts/Doto-Black.ttf` — `7afad84adc091028799e85378aa5115903d8099f3774e2cf062accddf46e4185`
- `crates/rf-app/assets/fonts/InalSans-Bold.ttf` — `c2cf4b644c906340306f6ef9b8c90f9b469ad8a5182bab1dabfea13074712b89`
- `crates/rf-app/assets/fonts/InalSans-Medium.ttf` — `d171a36d2c864660ec65115a79e5911a4d9cad8d0f21bab40fd7e89774ccbd3f`
- `crates/rf-app/assets/fonts/InalSans-Regular.ttf` — `984af3a96819b1578e928a858c415042b384ea90edc5b0705207eebd81e74735`
- `crates/rf-app/assets/fonts/InalSans-SemiBold.ttf` — `259aeba3b746fb1aa2d3dbbcabf7de0861b229c477aff66f8d1764229c38b57e`

Lucide-folder SVG count: 283; inventory aggregate SHA-256 (sorted filename + space + content SHA256 + newline): `d9066ebdfaf96b2d1db6a947b3e9c4cd713de3fb3b46857d17bd194356a202bf`.

Validation: all ten staged artwork destinations matched their mapped portable originals. Recheck the archive and resources after linking.

## Commander addition

The eighth embedded font, [JetBrains Mono Regular v2.304](https://github.com/JetBrains/JetBrainsMono/blob/cd5227bd1f61dff3bbd6c814ceaf7ffd95e947d9/fonts/ttf/JetBrainsMono-Regular.ttf)
is redistributed unchanged (SHA256 a0bf60ef0f83c5ed4d7a75d45838548b1f6873372dfac88f71804491898d138f).
Copyright 2020 The JetBrains Mono Project Authors; SIL OFL 1.1. The ZIP must include
JetBrainsMono-OFL.txt from [this revision](https://github.com/JetBrains/JetBrainsMono/blob/cd5227bd1f61dff3bbd6c814ceaf7ffd95e947d9/OFL.txt)
(trailing whitespace trimmed). No external artwork is used for the pane frames or keys.

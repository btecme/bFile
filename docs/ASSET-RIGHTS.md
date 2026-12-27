# bFile Windows full-app asset rights ledger

Audit: 2026-12-27; branch `full-app`; source HEAD `57f871facbe1244640f0ea35d77a6c3eba92d1fe`.
Source/staging audit, not a legal opinion or release clearance. No Windows executable/ZIP was available for byte-level verification in this audit. Revalidate the final archive, linked feature graph and any later changes.

## Release boundary and evidence

`portable/stage.py:stage()` copies tracked root files and crates/vendor/tools/.cargo into a disposable source tree. This is NOT the distribution boundary: `build.ps1` bundles only six mapped Windows PE files, .portable, notices, selected docs and generated metadata. Tests, examples and upstream artwork in the checkout are not automatically loose release files. `target/final-stage` points to `target/bf-h9krt_8v`; this is staged source, not proof of a produced Windows release. `target/meta.json` inventories 693 packages, including host/test/unused dependencies; it is not a final linked-asset manifest.

### Replaced artwork

`portable/stage.py` replaces all ten app artwork entries: rustyfiles.ico→folder.ico; directlook.ico→look.ico; rustyfiles-small.svg and rustyfiles.svg→folder.svg; rustyfiles-wordmark.svg→wordmark.svg; rustyfiles.png→folder.png; directlook.svg and directlook-small.svg→look.svg; splash.webp and splash.gif→same portable filenames. Consequently, an upstream logo's rights cannot simply be assumed to describe the replacement. Portable SVGs inspected are path-only geometry, with no external images/fonts. They contain no attribution or author declaration. Creation history, ownership assignment and conversion provenance for raster/ICO/splash derivatives were not independently established. Obtain owner confirmation/source history for all portable artwork; if that cannot establish rights, replace with documented owned/licensed artwork before publication. Do not claim MIT automatically clears artwork from unknown sources.

`brand.rs:11–24` embeds replaced wordmark/small mark plus three brand fonts. PE RC/build resources embed the replaced ICOs. Trace compiled resource bytes against these staged replacements before shipment.

### Icons8 — attribution remains, legacy theme images removed

Upstream commit 587c8b4ce added the About link and noted adapted artwork, but also **deleted** all six menu PNGs (invert selection, redo, select all, select none, settings, undo). No windows-theme asset directory remains in v1.3.4. For Undo, rf-app/src/icons.rs selects the installed Segoe Fluent Icons or MDL2 glyph U+E7A7; the regular Undo2 SVG matches Lucide. No surviving Icons8 image was identified. The user-triggered link in settings_view.rs still points to https://icons8.com/icon/Ey9jEx96rxU0/undo. Do not restore the deleted PNGs without verifying the acquisition terms.

Primary publisher documentation retrieved: https://icons8.github.io/icons8-docs/web-app/licensing/ (200). Exact relevant terms: free icons require reference/link in appropriate product location; **“Desktop software - please put the link in the About dialog”**; it prefers a direct icon link. That page describes free PNG downloads up to 100×100 and SVG exceptions for Popular Icons/Logos; paid downloaded materials may be used after subscription subject to the paid agreement's restrictions. These are publisher docs, potentially older than current contractual terms. `https://icons8.com/license` and the exact Undo page returned 403; current icon format/style/license and acquisition date could not be verified. No purchase receipt or written transfer/redistribution grant was supplied or searched in private accounts.

Retain About attribution. If a binary audit reveals other adapted art, verify its exact license, format, size and acquisition date or replace it. Attribution alone does not clear all formats or grant ownership.

### All 283 SVGs in rf-ui/assets/icons

* 277 match [lucide-static 1.43.0](https://registry.npmjs.org/lucide-static/-/lucide-static-1.43.0.tgz), archive SHA256 13991ec616dc5efcc6302f9ded70e30dd49387d0665ccb26d92a93cff6f515da. Compared canonical XML after stripping whitespace, comments and the root CSS class. Two more, face-grinning.svg and paw-print.svg, match [Lucide source](https://github.com/lucide-icons/lucide/tree/d12716834ef2abe45c351e72f023ab69b6738fe2/icons) byte for byte. Keep combined ISC/MIT terms and copyrights.
* **Review:** window-close, window-maximize, window-minimize and window-restore SVGs match [GPUI Kit assets](https://github.com/longbridge/gpui-kit/tree/205a0ad6448374b10870cc8ab582d9ca85912375/crates/assets/assets/icons) byte for byte, not Lucide. Introduced in GPUI title-bar change fdca75d5a. Its assets manifest declares Apache-2.0, but its README specifies Apache for code and separate Lucide terms without expressly identifying the retained custom SVGs. Bundle [Longbridge’s Apache notice](https://github.com/longbridge/gpui-kit/blob/205a0ad6448374b10870cc8ab582d9ca85912375/LICENSE-APACHE) as GPUI-Kit-APACHE.txt; btec main should confirm application to these four or replace before release.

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

## Shipment checklist

Already copied by current build.ps1: root LICENSE; current/LICENSE; THIRD-PARTY-NOTICES.md; root InalSans-OFL.txt; root OFL.txt (brand fonts); root unicode-license.txt; crates/rf-ui/assets/icons/LICENSE-LUCIDE; generated DEPENDENCIES.txt (not by itself proof full license texts are included).

Also require the Longbridge notice, InalSans-README.txt and both rights ledgers in the ZIP. The ZIP gate checks the notice paths. No fabricated Icons8 license has been created.

## Asset identity evidence (SHA-256)

These identify reviewed inputs, not proof of ownership. All glyph filenames can be enumerated with `find crates/rf-ui/assets/icons -name '*.svg'`; aggregate below hashes sorted filename + content hash lines.

- `portable/folder.ico` — `dfd2a0f419c2271328cdd9583cd4613b92983fea9369f60d5b990a73551a4b0c`
- `portable/folder.png` — `22ac802f084b115fb5c1916cc6dc07f4f9f5ff3ef6408913ca07d09a9565c4b0`
- `portable/folder.svg` — `c355e1f60527329c17759624b9351cb4e0c8160765be926f06e146cf471cbf07`
- `portable/look.ico` — `4ddf9a5d0107c5d206fc2fabddd1ec443c8ede8a449e690d7a95311372c22d78`
- `portable/look.png` — `4f93916ac4ced16e681fff2b16da065683766033abb54c7dd5b99e8828ea8e29`
- `portable/look.svg` — `2b5a81c254149e4666ff93722912c2e5135e86d1025f7b20d02d2319ed1bdad2`
- `portable/splash.gif` — `17e1e69d3b00482171368a4a5f36ca6aa79ed720e23dbc89fe980621271e5bca`
- `portable/splash.webp` — `2711cc63425e3aeab433980e206aac54cb3fc6f39ab9f39329beb5176cc90ffb`
- `portable/wordmark.svg` — `6b2ed6338f22aaad913c50e8580b358d6c75438fc5efa97986a3cda61f7f4229`
- `crates/rf-app/assets/fonts/BricolageGrotesque-Regular.otf` — `b6c80e9ac7da7ec5b0c34758b359dc027272861cd9438f689884d4d76a8cd66d`
- `crates/rf-app/assets/fonts/BricolageGrotesque96pt-SemiBold.otf` — `354796814dd88cb2ba4d24fd9fd80514d4af70795aeb029f1eed17da60f51796`
- `crates/rf-app/assets/fonts/Doto-Black.ttf` — `7afad84adc091028799e85378aa5115903d8099f3774e2cf062accddf46e4185`
- `crates/rf-app/assets/fonts/InalSans-Bold.ttf` — `c2cf4b644c906340306f6ef9b8c90f9b469ad8a5182bab1dabfea13074712b89`
- `crates/rf-app/assets/fonts/InalSans-Medium.ttf` — `d171a36d2c864660ec65115a79e5911a4d9cad8d0f21bab40fd7e89774ccbd3f`
- `crates/rf-app/assets/fonts/InalSans-Regular.ttf` — `984af3a96819b1578e928a858c415042b384ea90edc5b0705207eebd81e74735`
- `crates/rf-app/assets/fonts/InalSans-SemiBold.ttf` — `259aeba3b746fb1aa2d3dbbcabf7de0861b229c477aff66f8d1764229c38b57e`

Lucide-folder SVG count: 283; inventory aggregate SHA-256: `5562fcdebf6373066491bafe5516a46664abad2f3844fbcff017b268d6d8230f`.

Validation: all ten staged artwork destinations matched their mapped portable originals. Recheck the archive and resources after linking.

## Commander addition

The eighth embedded font, [JetBrains Mono Regular v2.304](https://github.com/JetBrains/JetBrainsMono/blob/cd5227bd1f61dff3bbd6c814ceaf7ffd95e947d9/fonts/ttf/JetBrainsMono-Regular.ttf)
is redistributed unchanged (SHA256 a0bf60ef0f83c5ed4d7a75d45838548b1f6873372dfac88f71804491898d138f).
Copyright 2020 The JetBrains Mono Project Authors; SIL OFL 1.1. The ZIP must include
JetBrainsMono-OFL.txt from [this revision](https://github.com/JetBrains/JetBrainsMono/blob/cd5227bd1f61dff3bbd6c814ceaf7ffd95e947d9/OFL.txt)
(trailing whitespace trimmed). No external artwork is used for the pane frames or keys.

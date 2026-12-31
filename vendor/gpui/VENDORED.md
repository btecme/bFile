# Vendored gpui

Source: https://github.com/gelenmedya/rf-gpui, commit `53f1ec86814bedabd8a926401a0db8a3b95e85cd`, `crates/gpui`.
Licence: Apache-2.0; unchanged full text in LICENSE-APACHE.

Workspace inheritance is expanded by portable/prepare_gpui_vendor.py. Sibling crates stay pinned to that revision; no dependency upgrade is intended.

Source-only test/example fonts in assets/fonts are pinned in portable/gpui-test-assets.json with their original OFL notices. They are not copied into the portable runtime bundle.

bFile changes: std DefaultHasher replaces SeaHash in clipboard change detection. See src/bfile_clipboard_hash.rs.

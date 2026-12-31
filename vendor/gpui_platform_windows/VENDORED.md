# Vendored gpui_platform_windows

Source: https://github.com/gelenmedya/rf-gpui, commit `53f1ec86814bedabd8a926401a0db8a3b95e85cd`, `crates/gpui_platform_windows`.
Licence: Apache-2.0; unchanged full text in LICENSE-APACHE.

Workspace inheritance is expanded by portable/prepare_gpui_vendor.py. Sibling crates stay pinned to that revision; no dependency upgrade is intended.

Source-only test/example fonts in assets/fonts are pinned in portable/gpui-test-assets.json with their original OFL notices. They are not copied into the portable runtime bundle.

bFile changes: private Windows clipboard text-hash and metadata formats use a bFile/std-v1 namespace, isolating upstream SeaHash metadata. Standard text/image/file formats are unchanged.

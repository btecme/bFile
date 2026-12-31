# Windows preview: dependency notices and holds

Do not interpret a successful preview build as distribution approval.
The locked Windows Cargo metadata includes build/test dependencies and vendored code; metadata membership is not proof every package links.

## Review required by btec main

- **Clipboard dependency replacement:** the candidate uses the standard-library DefaultHasher in two locally patched GPUI crates, pinned to the recorded upstream revision. SeaHash is removed from the lockfile and resolved graph. Private bFile clipboard metadata formats are isolated from upstream hashes; standard clipboard formats remain unchanged. See vendor/gpui/VENDORED.md and vendor/gpui_platform_windows/VENDORED.md. This change still requires the attended clipboard checks in the candidate checklist.
- **File-level copyleft:** option-ext 0.2.0 and the 13 Symphonia 0.5.5
  packages declare MPL-2.0. DEPENDENCIES.txt includes terms and an exact
  source archive URL for each. Verify source availability to recipients,
  any modifications, and MPL 2.0 sections 3.1–3.4 before distribution.
  Preserve access to corresponding covered sources, including any changes.
- **Evidence exceptions:** russh-cryptovec 0.66.0 has dirty VCS metadata;
  seven published Rust files and the original Cargo manifest match release
  tag v0.66.0 exactly. Velopack 1.2.161 is modified by Rusty Files; the MIT
  text is from the same official version, not a claim of source identity.
  zune-inflate 0.2.54 declares three alternatives; its repository provides
  Zlib text plus an MIT/Apache header, not three full licenses. Lyon supplies
  full MIT terms plus a short Apache notice. Do not assume those abbreviated
  notices alone satisfy an alternative license. Review the applicable grants.
  For artwork and fonts, see ASSET-RIGHTS.md.

## Reproduction and updates

With Python 3.11+ and the locked dependencies cached, run
`python portable/notices.py target/DEPENDENCIES.txt` from the repository
root (create target first). Packaging calls the same script from staged
sources. Set CARGO_NET_OFFLINE=true to prohibit Cargo downloads.

The previously missing entries are keyed by exact name and version in
portable/licenses/sources.json. For 38, pinned texts were retrieved from
the source repository at the packaged .cargo_vcs_info.json commit or the
release tags noted above. This includes the previously overlooked LICENCE
and LICENSES/ paths. Each path was checked against its Git tree blob.
Identical files share a local copy. The ledger records source revisions,
crate checksums where available, text SHA256s and source copyright lines.
The ZIP embeds the texts and provenance in DEPENDENCIES.txt. The candidate removes the former SeaHash exception. Notice assembly now fails on every missing project text; a generic SPDX reference never clears a missing notice.

For each update compare Cargo.lock and the package manifest, inspect the
published source and exact revision (including subdirectories, NOTICE and
copyright headers), then refresh text bytes and pins. Review changed
license expressions and source availability. Unknown missing texts, stale
records, mismatched checksums and changed pinned files fail packaging.
Finding a license file is not proof of completeness for other dependencies.

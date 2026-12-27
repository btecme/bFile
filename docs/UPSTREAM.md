# Updating bFile without losing the Windows application

The comparison point is [v1.3.4](https://github.com/gelenmedya/rustyfiles/releases/tag/v1.3.4),
commit 2b7940947639e814be8354182bf47145d4df56d2, also in portable/base.txt.
Keep upstream history. Follow main for fixes, not as the automatic baseline.
Never merge or publish unattended. See [the feature and network audit](BFILE-AUDIT.md).

## Review a release

1. Use a clean clone of bFile. If missing, add the read-only source with
   `git remote add upstream https://github.com/gelenmedya/rustyfiles.git`
   and `git remote set-url --push upstream /dev/null`. Check the remote URLs.
   Fetch with `git fetch upstream main --tags`. Check provenance, release notes,
   regressions and issue reports. Require a newer stable release, not a draft or beta.
2. Replace X.Y.Z with the candidate. Verify `git rev-parse 'vX.Y.Z^{commit}'`.
   Run `python portable/review.py vX.Y.Z` (read-only, no checkout or merge).
   Inspect the full `git diff v1.3.4 vX.Y.Z` too; substitute the recorded base.
   Review executable hooks before running anything. Inspect copy, move, rename,
   overwrites, links, cancellation, low-space paths, delete flags, bin sizing,
   permissions and UAC, update and network clients, startup, protocol handlers,
   new storage locations, registry, processes, dependencies, native build scripts,
   Cargo.lock, licenses, signing, workflows, settings migrations and every locale.
3. Only after human review, branch from the approved bFile tip:
   `git switch -c test/upstream-X.Y.Z`, then `git merge --no-commit --no-ff vX.Y.Z`.
   Resolve manually. Keep the manual workflow, not upstream publish/signing,
   sponsorship, bot or issue routing. Update portable/base.txt and this record.
   Inspect new strings and artwork missed by portable/stage.py. Reject any
   unexpected dependency changes or reactivation of disabled features.
4. Run `python portable/check_cloud.py` and `python portable/stage.py` at root.
   The latter prints a fresh ignored source tree. Review its branding.json,
   generated PE resources, translations, IDs, action namespaces, protocol and
   serialized setting keys. Do not publish an ordinary unstaged cargo build.
   Run `cargo test --locked -p rf-core -p rf-i18n --lib` and
   `cargo test --locked -p rf-settings --lib bfile_shell_boundary_tests`
   and run `cargo test --locked -p rf-i18n --test english_only` in that tree. Keep unrelated upstream tests and investigate changed expectations.
5. Commit to the test branch only. From the clean repository root on Windows x64
   run `pwsh -File ./build.ps1`, or manually dispatch **Portable x64** on that ref.
   Require the focused Windows tests, release link, six PE identity checks, ZIP
   layout and SHA256. Compare extracted file hashes to build.json. Review
   DEPENDENCIES.txt including every REVIEW entry against source licenses. The
   upstream notices do not alone establish license completeness for distribution.
   Follow docs/DEPENDENCY-RIGHTS.md and docs/ASSET-RIGHTS.md. Recheck all
   version pins and resolve rights holds before public distribution.

## Disposable Windows desktop gates

- Extract to a private writable directory on NTFS beside an installed upstream
  copy, then repeat on removable media and a read-only folder. Monitor Procmon,
  child processes and network. Check no prior settings migrate, no writes to
  upstream data, no shell registration, no automatic updater/add-on traffic.
  Compare AppUserModelIDs, mutexes, pipes, notifications, icons, splash, title,
  settings and every helper. Launch both, open a second folder, close and restart.
  Test on Turkish and another non-English Windows installation, including an
  imported Turkish settings file. Require English on launch, restart, preview,
  helper confirmations and errors. No language selector, Turkish fallback or
  "English label unavailable" placeholder. Do not translate filenames, external
  messages or Windows-owned controls. Check credits separately from branding.
- Verify every retained feature in BFILE-AUDIT.md, including dragging tabs between
  windows, both panes, Space previews, shortcut edits, settings reset, archive
  edits, local theme, Dock alongside Explorer, elevated copy and Ferry. Search
  for disabled settings and check stale CLI arguments, Quick setup, tray and
  restored sessions. Check [cloud exclusions](CLOUD-TEST-PLAN.md) without sign-in.
- Exercise real copy, same- and cross-volume moves, rename, collision, confirmed
  overwrite, changed target, locked files, long paths, sparse files, junctions,
  mid-transfer cancel and a nearly full disposable VHD. Verify bytes, errors,
  source survival and no unintended overwrite. Never fill a system disk.
- In the staged tree, on an attended disposable VM only, run
  `cargo test --locked -p rf-win --lib bfile_shell_recycle_vs_erase -- --ignored --nocapture`.
  Confirm first item in the bin, restore to another folder and compare contents;
  second must be absent. Never empty a real user's bin. Repeat through the UI
  with restricted/disabled bin and 150 GiB sparse input. Decline any permanent
  prompt and verify the source survives. The maintainer linked #4604 to #3806:
  fe8d7422c3db9c38afbafe65560f915233628b2e partitions oversize items before
  unattended shell submission and 535acf0d9 skips the empty pass. Preserve both.
  CI fakes shell responses and disk-full errors, not the actual desktop or disk.
- Skip/defer a release with little benefit, unclear provenance, expanded
  permissions, rights or network scope, risk to data, failed tests, or unverified
  Windows gates. Before committing a failed trial, use `git merge --abort`.
  Keep the known-good branch and package. Promotion requires separate approval.

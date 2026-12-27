# bFile · portable Windows file manager by b-tec

**Based on [Rusty Files](https://github.com/gelenmedya/rustyfiles) by Özer Güzel (gelenmedya).**
bFile is an independent project, not affiliated with or endorsed by upstream.
This repository preserves the original Git history through [v1.3.4](https://github.com/gelenmedya/rustyfiles/releases/tag/v1.3.4).

MIT; see LICENSE. The portable ZIP includes DEPENDENCIES.txt for its Cargo dependencies. THIRD-PARTY-NOTICES.md is preserved as upstream attribution; its app names and asset references describe upstream, not this executable. The placeholder folder icon is an original geometric drawing, not an upstream asset.

The interface is English only, regardless of Windows display language. Windows-owned dialogs and user content keep their own language.

This is the full Windows rf-app with its native tabs, previews, settings and file operations, not a separate front end. **Unverified development build: test on disposable data only.** No updater, shell takeover, add-on store or Hyperdrive.

Build from a clean checkout on Windows x64 with stable Rust MSVC (1.98+), VS C++ Build Tools, Windows SDK, Git, Python 3.11+ and PowerShell 7.4+: run `pwsh -File ./build.ps1`. Only this staged build applies bFile identity; do not launch or distribute raw Cargo output. Extract the entire ZIP from target/dist to a writable private local folder and start the root bFile.exe. Keep current/ intact.

[Release review and Windows tests](docs/UPSTREAM.md) · [Cloud safety plan](docs/CLOUD-TEST-PLAN.md)

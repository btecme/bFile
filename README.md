# bFile

**Based on [Rusty Files](https://github.com/gelenmedya/rustyfiles) v1.3.4 by Özer Güzel (gelenmedya).** This independent b-tec project is not endorsed by upstream.

bFile is a portable, English-only Windows x64 file manager with tabs, dual panes and file previews.

**Development preview:** The full Windows build has not been verified. Use disposable test files only.

## Build on Windows x64

1. Install Git, stable Rust MSVC (1.98+), Visual Studio C++ Build Tools, Windows SDK, Python 3.11+ and PowerShell 7.4+.
2. From a clean checkout, run `pwsh -File ./build.ps1`. This step applies bFile branding; raw Cargo output does not.
3. Extract the entire ZIP from `target/dist` to a writable private folder. Run the root `bFile.exe` and leave `current/` intact.

[MIT license](LICENSE) · [Third-party notices](THIRD-PARTY-NOTICES.md)

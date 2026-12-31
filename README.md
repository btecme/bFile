# <img src="portable/bfile.png" width="64" height="64" alt=""> bFile

**Based on [Rusty Files](https://github.com/gelenmedya/rustyfiles) v1.3.4 by Özer Güzel (gelenmedya).** bFile exists because of that work, and we are grateful for it. This independent b-tec project is not endorsed by upstream.

bFile is a portable Windows file manager with tabs, dual panes and file previews, for people who work in English first.

**Private candidate for Windows x64. Not code-signed.** The packaged build.json records the exact source commit, tool versions, binary hashes and selected automated test scope for this package. A completed build is not an attended file-safety qualification. Hands-on checks of clipboard metadata, deletes, drives and the full feature set remain outstanding. Use disposable test files only; keep backups. This candidate is not a public release.

## Where it comes from and who it is for

Foreign software is embraced. We are calling it what it is, with full transparency, so nothing is lost in translation. We are building for English first Western users and their content and data. We love all people and all languages. Diversity is strength.

If you want another language, use [Rusty Files](https://github.com/gelenmedya/rustyfiles). It supports 49.

## Why bFile

### English first

The interface is in English only. Your file names and parts of Windows keep their own language.

Dates and times follow your Windows settings, and recent files show how long ago they changed. Sizes show as KB, MB and GB, counted in steps of 1,024, with a decimal point. You can change the units. We know this from the code and have not yet checked it on a Windows desktop.

### Speed

We have not measured bFile on Windows yet, so we quote no speeds. Here is [how we plan to measure it](docs/BFILE-AUDIT.md#windows-measurement-plan).

### Your files

bFile uses the Rusty Files engine to copy and move, and adds tests around it.

The tests for its fast copy path check that:

- an existing file is not overwritten without a replace instruction
- if the destination is locked or the disk is full, the original stays
- if you cancel partway through a replacement, the original stays and the partial copy is removed

For delete, the tests check that a file too big for the Recycle Bin is not permanently deleted without asking. The normal view keeps a permanent delete option. In Commander mode, F8 only sends items to the Recycle Bin and refuses the ones it cannot safely recycle.

These tests are part of the Windows build. They do not cover a drive being pulled or a power cut. Keep a backup.

Read the [copy tests](crates/rf-win/src/bfile_fastcopy_tests.rs) and [delete tests](crates/rf-win/src/bfile_fileops_tests.rs).

### Private and predictable

- **Portable.** Settings and scratch files stay in `bFile.data`, beside the app. Anyone who can open that folder can read its history.
- **No bFile account.**
- **No surprise updates.** bFile does not update itself or check for new releases. You will need to get new versions yourself, including security fixes.
- **Windows stays as it was.** bFile does not make itself your default file manager, take over Win+E or replace the taskbar.
- **Network use.** Some features go online when you use or set them up, such as remote folders, web search, weather and calendar subscriptions. Windows may also go online on its own. See [the network addresses we found in the code](docs/BFILE-AUDIT.md#runtime-destinations-and-triggers). The list comes from reading the source, not from watching network traffic.

The add-on store, cloud drives, the built-in downloader and self-update are switched off.

### Maintained by b-tec in Illinois

We watch Rusty Files for new releases. A person reviews and tests each one before we adopt it. Review can delay a fix, so security notices come first.

## Commander mode

An optional classic blue view with two panes. It is off until you turn it on with the **NC** button at the right end of a folder's status bar.

Tab switches sides. F5 copies, F6 renames or moves, F7 makes a folder, F8 recycles, and F10 asks before leaving the view.

## How we decide

Our [First Principles](https://www.b-tec.org/first-principles) and [Digital Product Standards](https://www.b-tec.org/standards) guide bFile. We weigh performance and security with each decision, and [write down the evidence and the cost](docs/DECISIONS.md).

- [Start With Reality](https://www.b-tec.org/first-principles#start-with-reality): one interface language we can review.
- [Design for Independence](https://www.b-tec.org/first-principles#design-for-independence): a portable folder that does not replace itself.
- [Design for Change and Failure](https://www.b-tec.org/first-principles#design-for-change-and-failure): bFile leaves Explorer in charge.
- [Prefer Simplicity, Not Simplism](https://www.b-tec.org/first-principles#prefer-simplicity-not-simplism): the add-on store and cloud drives stay off.

Found a problem? [Report an issue](https://github.com/btecme/bFile/issues).

## Build on Windows x64

1. Install Git, stable Rust MSVC (1.98+), Visual Studio C++ Build Tools, Windows SDK, Python 3.11+ and PowerShell 7.4+.
2. From a clean checkout, run `pwsh -File ./build.ps1`. This step applies bFile branding; raw Cargo output does not.
3. Extract the entire ZIP from `target/dist` to a writable private folder. Run the root `bFile.exe` and leave `current/` intact.

[MIT license](LICENSE) · [Third-party notices](THIRD-PARTY-NOTICES.md)

# bFile decisions

Following b-tec’s [Read them as a working practice](https://www.b-tec.org/standards#reading-standards), we distinguish source evidence from measured results. **Windows performance has not been measured yet.** See the [Windows measurement plan](BFILE-AUDIT.md#windows-measurement-plan).

### 1. Disable self-update

The launcher starts the app directly, skipping updater startup and feed requests. An upstream release cannot replace bFile automatically, but we must track security fixes ourselves. Evidence: `rf-launcher/src/main.rs`, `rf-app/src/installer.rs` and the package list in `build.ps1`. Principle: [Design for Independence](https://www.b-tec.org/first-principles#design-for-independence).

### 2. Keep the add-on store and Hyperdrive off

No catalog refreshes, helper downloads or cloud sign-ins. This removes background work and avoids running downloaded tools or granting cloud write access. Evidence: the disabled gate in `rf-app/src/addons.rs`; [cloud review](CLOUD-TEST-PLAN.md) found that a read-only mount does not restrict separate transfer actions. Principle: [Prefer Simplicity, Not Simplism](https://www.b-tec.org/first-principles#prefer-simplicity-not-simplism).

### 3. Ship a portable folder

Settings and scratch files stay beside the app. That avoids profile migration, but a slow USB drive can slow cache writes. Separate data protects an installed copy; anyone with access to the folder can read its history. Evidence: `rf-win/src/portable.rs` and its path tests. Principle: [Design for Independence](https://www.b-tec.org/first-principles#design-for-independence).

### 4. Leave Explorer in control

Skip shell registration, Win+E interception, taskbar replacement and file-dialog hooks. This avoids work at startup and keeps normal Windows navigation available if bFile crashes. Evidence: the settings import test passed; registry and crash behavior still need a Windows desktop. Principle: [Design for Change and Failure](https://www.b-tec.org/first-principles#design-for-change-and-failure).

### 5. Ship an English-only interface

Omit other UI catalogs from the executable. This reduces embedded data, not necessarily launch time. It also lets us review one set of warnings and confirmations, but users must understand English. Evidence: the production resolver test and staged English audit passed. Principle: [Start With Reality](https://www.b-tec.org/first-principles#start-with-reality).

### 6. Review stable releases before adoption

Watch upstream main, compare stable tags on a test branch and merge only after human review. Check for slower browsing and transfers as well as unsafe deletes, new permissions and network calls. Review can delay fixes, so prioritize security advisories. Evidence: [update procedure](UPSTREAM.md), read-only diff tool and verified inclusion of both oversized-file fixes in v1.3.4. Principle: [Automate What Should Exist](https://www.b-tec.org/first-principles#automate-what-should-exist).

### 7. Make Commander a temporary workspace

Two independent folder views leave the normal tabs, selection and layout alone.
The views, key interceptor and JetBrains Mono registration are created only on entry.
This costs extra memory and directory reads while active. Only visible rows are
drawn. Actions require a current listing; a refresh invalidates pending confirmations.
F8 refuses items the existing fast Recycle Bin engine cannot safely recycle instead
of offering permanent deletion. Evidence: Commander model and strict recycle tests;
Windows input latency and off-mode cost not measured yet. Principle:
[Prefer Simplicity, Not Simplism](https://www.b-tec.org/first-principles#prefer-simplicity-not-simplism).

### 8. Share the BDF title bar and blue palette without forcing a theme

Put the icon and name before the tabs and the b-tec Built link before the
window controls. Keep the bolt in the icon, out of the preview and status bar.
The link opens the b-tec site only on activation. Giving tabs and window
dragging priority costs the link, then the name, in narrow windows.
Use BDF's blue, text and soft selection colors by default. Respect saved
Windows, custom and theme choices and defer to high contrast. Keep the
drive meter and Commander colors separate. Evidence: settings round trips,
palette tests and [caption checks](BFILE-AUDIT.md#interface-branding). Principle:
[Design for Independence](https://www.b-tec.org/first-principles#design-for-independence).

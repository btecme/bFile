# bFile versus Rusty Files 1.3.4 (Windows x64)

Source comparison, not a Windows certification. The supported build is build.ps1.
It stages the upstream workspace, not a second app. Raw Cargo artifacts still use
upstream target names. The root launcher directly starts current/bFile.exe.
No installer, Velopack Update.exe, automatic signing, ARM64 or Store package.
The old reduced front end is not in this branch.

## Commander mode (Windows preview)

Use **NC** at the right end of a folder’s status bar. It is off by default.
The preference restores on the next normal workspace launch, never in a picker.
NC toggles back directly. F10 asks before leaving this view; it never exits the app.
Tabs remain in the title bar. The two temporary lists start from the original
folders (one folder opens twice; virtual locations fall back to the user profile).
They have their own cursors, marks and navigation. Leaving discards those temporary
views, not real filesystem changes. Normal tab selection and preferences are not
copied into or overwritten by this mode.

- Tab switches sides. Arrows, Home/End, Page Up/Down, Insert to mark and advance,
  Esc to clear, type to jump, +/− to mark/unmark a wildcard pattern, * to invert.
  Enter opens one item. Backspace or Ctrl+PageUp goes up. Ctrl+R refreshes.
- Click or press F1 Help, F3 View (one file, preview), F4 Edit (one file, configured
  editor), F5 Copy, F6 RenMov (move across panes or rename one item in place),
  F7 MkDir (existing folder-name dialog), F8 Delete, F10 Quit. Pick a different
  destination for transfers. Ctrl+Z/Y use the app's undo and redo.
- The file list must own focus. Other bindings do not operate on the hidden tab.
  Leave Commander for custom shortcuts, the existing permanent-delete shortcut,
  virtual folders, archive interiors and remote protocols. The normal address
  bar targets the underlying tab, so no command line is included.
- Confirmed operations use the existing application engines. A watcher refresh
  can require choosing a row again. Do not infer filesystem identity guarantees
  from UI generations: external changes after dispatch remain possible.
  F8 and redo require the native fast recycling path (plain fixed NTFS location
  with a trusted existing bin and adequate room). Unsupported items are refused,
  never sent to a permanent-capable fallback. Partial results retain undo pairs.
  The launcher and Windows shell can still open a selected file's association.
- Commander uses the normal Windows short date and Dock short time. On entry
  it measures sample dates and times in JetBrains Mono for both panes. Reopen
  Commander after changing regional settings. Check 12/27/2026 10:22 AM and
  27.12.2026 22:22, single digits and custom AM/PM labels against Windows.

### Windows desktop gates (not proven by a Linux preview)

1. Save one- and two-pane sessions with different active sides, tabs, selections,
   custom shortcuts, theme, colors, sorts and columns. Toggle twice; compare
   state. Relaunch on/off. Check no Commander takeover in a picker. Outside,
   check default F5/F6 and the user's overrides. Test F10 Cancel and Leave.
2. In disposable A/B folders put identical filenames with different contents.
   Test every key and button on both sides, marks apart from cursor, rapid Tab,
   held keys, empty folders, failed loads and deferred folder enumeration. Rename
   or remove a marked item during each confirmation. A stale action must stop;
   never substitute the cursor, the hidden tab, or the opposite side's marks.
3. Inspect F5/F6 source, count and destination. Cancel, exercise collisions,
   mid-transfer cancel, undo and redo. Move/rename a folder open opposite.
   Verify F8 lists names, Cancel does nothing, normal recycle restores, then
   undo and disable/fill the bin before redo. Test disabled, undersized and
   unavailable bins and links: no permanent fallback. Check actual contents.
4. Check Narrator names, marks, active row, Tab and keypad layout on Windows.
   Test high contrast, wide and narrow windows and 100/150/200% scaling. Compare
   startup, memory and scroll latency off vs. the About-only commit and measure
   first entry, large-directory typeahead and marking while enabled.

## Interface branding

Settings → Appearance → Theme offers **b-tec blue** and **Use Windows accent**.
BDF fill / text / soft colors: dark #4B8BF5 / #8CB6FA / #243657, light
#1B63E0 / #1755C4 / #E3ECFD. Text on a filled button retains its contrasting
foreground. Saved Windows (empty string), custom colors and theme folders
take priority. High contrast bypasses the branded palette.

The title bar keeps the icon, drops the b-tec Built link first, then the name.
The link uses the identity file's website on click or keyboard activation only.
Tab reaches it in the normal window. In Commander, Tab switches panes and
Shift+Tab reaches the link. Escape returns to the files. No mark is added to
the preview pane or status bar. The rail's search and collapse controls share
the caption row, leaving vertical tab positions below it unchanged.

Check on Windows: title drag and double-click, Snap Layouts, tab reorder and
tear-off with a session label, narrow and compact windows, both vertical
rail widths, Commander, Narrator, focus on resize, live contrast changes,
and the link opening exactly once. Also check 100/150/200% scaling, Mica,
drive capacity colors and the two icons after Windows refreshes its cache.

## Feature comparison

| Area | Portable edition |
| --- | --- |
| Window and browsing | Same GPUI rf-app, tabs, tear-off windows, dual panes, sessions, navigation, sidebar, bookmarks and folder views. |
| File operations | Same Explorer engine and fast paths, copy/move, overwrite, cancellation, resume, undo/redo, bulk rename, recycle/permanent prompts and optional elevated helper. Added tests, not a replacement engine. |
| Analysis and organization | Same folder sizes, disk usage, duplicates, tags, Git, Organizer, indexing, HyperSearch and quick search. |
| Archives and conversion | Retain ZIP/7z/RAR/tar/ISO browsing, extraction, supported editing formats and media/document conversion. Archive scratch locations differ. |
| Preview | Retain thumbnails, pane and Space/DirectLook preview engine. Companion and displayed name bFileLook; verify keyboard hooks beside installed upstream. |
| Languages | English only, including fresh profiles and imports. The language selector is removed. Non-English catalogs are available to upstream unit tests only; source catalogs stay untouched. System controls, input methods, filenames and third-party text retain their own language. |
| Appearance | Existing local themes, HyperGlass, custom keyboard shortcuts, HyperMouse, brightness, standalone Dock/HyperIsland code retained. b-tec Commander and magnifier artwork. Store-hosted themes unavailable. |
| Connectivity | Ferry remains opt-in with upstream wire identifiers, separate settings. Existing remote file access retained. No sync added. |
| Shell | Explorer remains shell. No default handler/Win+E interception, Explorer catch, desktop overlay, taskbar hiding, tray/icon takeover, shell-key/switcher/volume interception or Open/Save replacement. Related pages and setup prompts hidden. Shell guard and dialog DLL still packaged, not registered. |
| Add-ons | No store, catalog, acquisition, existing add-on activation via store, Hyperdrive, HyperDownload, torrents or add-on-provided tools such as HyperTask. Built-in alternatives retained. |
| Help and updates | About links to bFile and credits upstream. No updater, upstream announcements, donation/review invitations or benchmark upload. Benchmark card/text remain; share links lead to the project, not hosted results. |
| Portability | bFile.data beside current/, no implicit installed-profile import. Explicit benchmark overrides use BFILE_CONFIG_DIR. Scratch on another volume may affect temporary hard-linked virtual drops. This is not a sandbox. |

## Runtime destinations and triggers

Static inventory of application code; not a wire trace or OS allowlist.

- Startup/restart: no bFile release polling. No updater, rclone, add-on host or
  store manifest request intended. Inactive endpoints include api.github.com,
  raw.githubusercontent.com, downloads.rclone.org, rclone.org, upstream GitHub
  release assets, rustyfiles.com (including /api/r), upstream Discord, donation,
  SourceForge and Store promotion. Check imported settings and background starts.
- About, explicit clicks: https://www.b-tec.org, https://www.b-tec.org/first-principles,
  https://github.com/btecme/bFile, https://github.com/btecme/bFile/issues,
  https://github.com/gelenmedya/rustyfiles (credit only), icons8.com.
  Benchmark social buttons open twitter.com, wa.me, www.reddit.com and www.linkedin.com.
- Quick search/open URL: www.google.com, www.bing.com, duckduckgo.com,
  search.brave.com, yandex.com, github.com, docs.rs or user-defined destinations.
  Network sign-in may open www.msftconnecttest.com/redirect.
- Weather location/forecast: geocoding-api.open-meteo.com and api.open-meteo.com.
  Configured calendar subscriptions may poll arbitrary HTTP(S) hosts. Restored
  tabs, shortcuts and shell handlers can contact remote resources without a new click.
- Ferry enabled: mDNS on the local network (224.0.0.251 / ff02::fb UDP 5353),
  paired peers over QUIC. Stream helpers use loopback. FTP/SFTP, SSH agent,
  SMB/UNC, mapped drives, Git, WSL, remote files, browsers, helpers, user
  commands and provider integrations have dynamic destinations. Windows itself
  may access network resources and write shell, reputation and cache data.
- Build only: GitHub Actions, github.com (rf-gpui, filmcraft, font-kit and xim-rs),
  crates.io index and static.crates.io, plus toolchain provisioning. No publishing.

## English release gate

Staging runs portable/check_english.py on the actual branded sources. It checks
the English table, inline pairs, marked translation calls, settings navigation,
selected direct UI literals and legacy names. Additional English pairs live in
rf-i18n/src/english_only.rs. The integration test uses the shipping resolver,
not the multilingual unit-test configuration. An unknown static label emits a
warning and English diagnostic, not its Turkish key. The gate does not prove
every dynamic error, macro expansion or Windows UI path: inspect those on a VM.

## US Windows formats

Source review, not a Windows observation. English UI language does not force US regional settings.

- **File-list dates and times:** Application mode is the default. It shows relative ages for the past seven days. Older and future timestamps use the Windows user’s short date and time without seconds. System mode uses that Windows format even for recent files. A typical US display is `11/17/2026 9:30 AM`; custom short dates and 24-hour time should follow Windows. Universal mode uses `YYYY-MM-DD HH:MM`. If Windows formatting fails, the local fallback is `DD.MM.YYYY HH:MM`. The Dock calendar also reads Windows short time and AM/PM labels when opened. Check a timed event and an all-day event after changing the Windows clock format and reopening the panel.
- **File sizes:** bFile formats these itself, not through Windows regional settings. The English default uses powers of 1,024, KB/MB/GB labels and a decimal point (1,536 bytes → `1.50 KB`). Users can choose decimal units (1,000) or binary IEC labels (KiB/MiB/GiB).
- **Evidence:** `crates/rf-settings/src/lib.rs` defaults, `crates/rf-app/src/settings.rs` format hooks, `crates/rf-win/src/datefmt.rs` Windows calls, `crates/rf-core/src/format.rs` thresholds and rounding, and `crates/rf-app/src/dock/cal_view.rs`. On Windows, compare recent and eight-day-old fixtures in all three modes, switch US 12/24-hour and custom short-date preferences, then check 1,000, 1,024 and 1,536 bytes in each unit mode.

## Windows measurement plan

After the first working Windows build, compare release builds of bFile and Rusty Files v1.3.4 on the same PC with identical disposable fixtures, settings and cache conditions. Record the build hashes, Windows version, hardware, storage and run count. Report median and p95 for repeated timings; separate cold and warm runs.

- Time launch to usable window, new tab to usable listing, and first paint and completion of a 100,000-entry folder under churn.
- Measure first and indexed searches, Space preview latency for image/PDF/video, scrolling stalls and cancellation response.
- Measure throughput for many small files and a large file, same- and cross-volume moves, archive extraction and recycling. Verify hashes, partial files, recovery and prompts alongside timings.
- Compare idle and peak CPU, working set, package size, disk writes and cache growth on SSD and removable storage. Trace startup and idle network requests, child processes and registry writes; investigate any unexpected activity before release.

## Changed paths and reasons

All paths below are relative to the repository root. See the generated
`branding.json` for each additional staged-only transformation, not a source diff.
<!-- inventory -->

- `.github/CODEOWNERS` (+0/−5): Remove upstream automation or upstream-only issue, ownership and funding routing.
- `.github/FUNDING.yml` (+0/−2): Remove upstream automation or upstream-only issue, ownership and funding routing.
- `.github/ISSUE_TEMPLATE/bug_report.yml` (+0/−39): Remove upstream automation or upstream-only issue, ownership and funding routing.
- `.github/ISSUE_TEMPLATE/config.yml` (+0/−11): Remove upstream automation or upstream-only issue, ownership and funding routing.
- `.github/pull_request_template.md` (+0/−9): Remove upstream automation or upstream-only issue, ownership and funding routing.
- `.github/workflows/badges.yml` (+0/−41): Remove upstream automation or upstream-only issue, ownership and funding routing.
- `.github/workflows/cache.yml` (+0/−65): Remove upstream automation or upstream-only issue, ownership and funding routing.
- `.github/workflows/ci.yml` (+0/−114): Remove upstream automation or upstream-only issue, ownership and funding routing.
- `.github/workflows/fuzz.yml` (+0/−56): Remove upstream automation or upstream-only issue, ownership and funding routing.
- `.github/workflows/moderate.yml` (+0/−80): Remove upstream automation or upstream-only issue, ownership and funding routing.
- `.github/workflows/release.yml` (+0/−381): Remove upstream automation or upstream-only issue, ownership and funding routing.
- `.github/workflows/sign-test.yml` (+0/−85): Remove upstream automation or upstream-only issue, ownership and funding routing.
- `.github/workflows/virustotal.yml` (+0/−116): Remove upstream automation or upstream-only issue, ownership and funding routing.
- `.gitignore` (+1/−0): Ignore stale local build cache when switching branches.
- `README.md` (+9/−696): Credit upstream and describe supported portable build only.
- `crates/rf-app/assets/fonts/JetBrainsMono-OFL.txt` (+93/−0): Redistribute the font with its licence.
- `crates/rf-app/assets/fonts/JetBrainsMono-Regular.ttf` (+-/−-): Lazy Commander monospace font.
- `crates/rf-app/src/addons.rs` (+40/−0): Refuse catalog, acquisition, installation, discovery; add regression checks.
- `crates/rf-app/src/addons_page.rs` (+6/−0): Block store entry, update checks and launch controls.
- `crates/rf-app/src/archive_view.rs` (+2/−1): Use portable scratch for archive previews.
- `crates/rf-app/src/background.rs` (+3/−0): Skip Windows integration recovery at startup.
- `crates/rf-app/src/bench.rs` (+2/−1): Isolate benchmark working data.
- `crates/rf-app/src/bench_view.rs` (+4/−36): Remove benchmark upload, distinguish project link.
- `crates/rf-app/src/branding.rs` (+267/−0): Resolve BDF colors and render the responsive title and website link.
- `crates/rf-app/src/command_palette.rs` (+1/−1): Remove store command.
- `crates/rf-app/src/dock/cal_view.rs` (+25/−2): Apply Windows short time and AM/PM labels to timed agenda entries; regression test.
- `crates/rf-app/src/dock/parts.rs` (+12/−2): Keep standalone Dock without shell parts.
- `crates/rf-app/src/dock/start.rs` (+2/−1): Keep generated drag and launcher scratch portable.
- `crates/rf-app/src/dock/start_drag.rs` (+2/−1): Keep generated drag and launcher scratch portable.
- `crates/rf-app/src/dock_page.rs` (+1/−1): Hide takeover guidance.
- `crates/rf-app/src/downloads_view.rs` (+2/−0): Gate add-on downloads view.
- `crates/rf-app/src/folder_view.rs` (+18/−5): Hide cloud/download actions and use isolated scratch. Expose readiness and listing generations to Commander.
- `crates/rf-app/src/hyperdownload.rs` (+10/−0): Block helper discovery, launch and connections.
- `crates/rf-app/src/hyperdrive.rs` (+8/−0): Disable cloud initialization and access.
- `crates/rf-app/src/hyperdrive/transfer/temp.rs` (+2/−1): Isolate dormant transfer scratch.
- `crates/rf-app/src/installer.rs` (+48/−48): Stop Velopack, update feeds, first-run takeover and promotions.
- `crates/rf-app/src/lib.rs` (+17/−3): Guard registration and dialogs; initialize English before dispatch.
- `crates/rf-app/src/look/viewers/font.rs` (+2/−2): Use English sample text in the font viewer.
- `crates/rf-app/src/ops.rs` (+8/−2): Use portable operation scratch. Share existing rename implementation with Commander.
- `crates/rf-app/src/picker.rs` (+3/−2): Isolate picker scratch.
- `crates/rf-app/src/preview_trace.rs` (+2/−1): Keep optional diagnostics portable.
- `crates/rf-app/src/properties_view.rs` (+1/−1): Keep drive capacity colors independent of branding.
- `crates/rf-app/src/settings.rs` (+13/−9): Apply portable persistence and disable add-on preferences.
- `crates/rf-app/src/settings_nav.rs` (+6/−2): Remove unavailable subpages from navigation and search.
- `crates/rf-app/src/settings_transfer.rs` (+2/−0): Enforce isolation on imported settings.
- `crates/rf-app/src/settings_view.rs` (+40/−116): Rework About and hide store, integration, language and update controls.
- `crates/rf-app/src/shell/cover.rs` (+3/−0): Prevent desktop takeover.
- `crates/rf-app/src/shell/keylayer.rs` (+1/−1): Do not intercept Win+E.
- `crates/rf-app/src/shell/taskbar_hide.rs` (+5/−0): Leave Windows taskbar alone.
- `crates/rf-app/src/status_center.rs` (+37/−4): Keep progress, cancellation and undo on recycle-only requests.
- `crates/rf-app/src/suggest.rs` (+12/−0): Remove unsafe Quick setup suggestions and upstream invitations.
- `crates/rf-app/src/tc_confirm.rs` (+6/−2): Surface stale Commander confirmations rather than silently ignoring them.
- `crates/rf-app/src/theme.rs` (+20/−9): Apply BDF blue defaults, watch Windows contrast and preserve the original meter accent.
- `crates/rf-app/src/themes_market.rs` (+2/−0): Suppress online theme catalog.
- `crates/rf-app/src/undo.rs` (+33/−14): Preserve strict recycling across partial restore and redo.
- `crates/rf-app/src/whats_new.rs` (+18/−4): Suppress automatic release pitches and excluded add-on cards.
- `crates/rf-app/src/workspace.rs` (+176/−70): Handle restored disabled pages safely. Wire the status toggle, focus and saved-mode restoration.
- `crates/rf-app/src/workspace/commander.rs` (+472/−0): Temporary pane models and guarded operation dispatch.
- `crates/rf-app/src/workspace/commander/model.rs` (+307/−0): Pure key mapping, row stamps, selection and regression tests.
- `crates/rf-app/src/workspace/commander/view.rs` (+566/−0): Virtual rows, accessible controls, high contrast and fixed-width panels.
- `crates/rf-archive/src/edit.rs` (+2/−1): Stage directory creation beside edited archive.
- `crates/rf-elevate/src/win.rs` (+3/−6): Use English administrator confirmations irrespective of Windows.
- `crates/rf-i18n/build.rs` (+2/−1): Exclude non-English catalogs from application binaries.
- `crates/rf-i18n/src/english_only.rs` (+13/−0): Additional English UI pairs without catalog edits.
- `crates/rf-i18n/src/lib.rs` (+33/−11): Pin loaded and resolved UI language and handle missing labels in English.
- `crates/rf-i18n/tests/english_only.rs` (+32/−0): Test the production resolver and every English table entry.
- `crates/rf-launcher/src/main.rs` (+4/−15): Start current executable directly, not Update.exe.
- `crates/rf-linux/src/lib.rs` (+3/−0): Match platform gate for shared code.
- `crates/rf-settings/src/lib.rs` (+99/−24): Isolate settings and scratch; default to English and normalize shell flags on load; test defaults and import. Remember Commander mode, default off.
- `crates/rf-settings/src/merge.rs` (+4/−1): Test ordinary concurrent changes and policy filtering after load.
- `crates/rf-shellguard/src/win/ui.rs` (+1/−4): Keep the guard dialog in English.
- `crates/rf-win/src/bfile_fastcopy_tests.rs` (+139/−0): New tests of real copy and rename engine, locks, cancel, disk full and long paths.
- `crates/rf-win/src/bfile_fileops_tests.rs` (+128/−0): New oversize, refusal, cancellation and attended deletion tests.
- `crates/rf-win/src/default_fm.rs` (+15/−0): Refuse folder and archive registration changes.
- `crates/rf-win/src/dialog_reg.rs` (+4/−0): Prevent dialog handler changes.
- `crates/rf-win/src/fastcopy.rs` (+10/−0): Include test module and test-only disk-full hook.
- `crates/rf-win/src/fastrecycle.rs` (+95/−0): Reject unsupported F8 paths without shell or permanent fallback.
- `crates/rf-win/src/fileops.rs` (+14/−2): Include test module and test-only capacity override.
- `crates/rf-win/src/handover.rs` (+2/−1): Keep process handover files portable.
- `crates/rf-win/src/lib.rs` (+3/−0): Define Windows takeover gate.
- `crates/rf-win/src/portable.rs` (+30/−155): Resolve adjacent storage, never import installed data or fall back to AppData.
- `crates/rf-win/src/remote.rs` (+2/−1): Use portable remote scratch.
- `crates/rf-win/src/shell_switch.rs` (+6/−0): Prevent replacement shell activation.
- `crates/rf-win/src/single_instance.rs` (+2/−1): Key instance groups on isolated storage.
- `crates/rf-win/src/taskbar_hide.rs` (+1/−1): Use a raw test-event name so Local has a literal namespace separator, not a carriage return.
- `crates/rf-win/src/thumbs.rs` (+2/−1): Keep thumbnail workspace portable.
- `crates/rf-win/src/vfiles.rs` (+2/−1): Route virtual file staging to portable storage.

New infrastructure: build.ps1 and .github/workflows/portable.yml drive packaging.
portable/ contains the identity, artwork, stage script, offline cloud guard, license
collector, stable base marker and read-only release diff tool. docs/UPSTREAM.md
and docs/CLOUD-TEST-PLAN.md describe the manual gates.

### Staged-only files

The following upstream inputs change **only in the temporary build directory**.
They remain unmodified by branding in Git. Action namespaces, settings schema
and Ferry wire identifiers are intentionally not product display strings.

**runtime literals / PE resources** (246)

- `crates/rf-app/build.rs`
- `crates/rf-app/examples/bench_cli.rs`
- `crates/rf-app/examples/thumb_probe/main.rs`
- `crates/rf-app/rustyfiles.rc`
- `crates/rf-app/src/addons.rs`
- `crates/rf-app/src/addons_page.rs`
- `crates/rf-app/src/address_cmd.rs`
- `crates/rf-app/src/admin_helper.rs`
- `crates/rf-app/src/archive_view.rs`
- `crates/rf-app/src/background.rs`
- `crates/rf-app/src/bench.rs`
- `crates/rf-app/src/bench_view.rs`
- `crates/rf-app/src/bookmarks_bar.rs`
- `crates/rf-app/src/command_palette.rs`
- `crates/rf-app/src/convert_audio.rs`
- `crates/rf-app/src/convert_cli.rs`
- `crates/rf-app/src/cursor_blur.rs`
- `crates/rf-app/src/desktop_page.rs`
- `crates/rf-app/src/dock/actions.rs`
- `crates/rf-app/src/dock/cal_feed.rs`
- `crates/rf-app/src/dock/control.rs`
- `crates/rf-app/src/dock/control_centre.rs`
- `crates/rf-app/src/dock/eject_view.rs`
- `crates/rf-app/src/dock/hover_preview.rs`
- `crates/rf-app/src/dock/hyperisland/open.rs`
- `crates/rf-app/src/dock/own_pins.rs`
- `crates/rf-app/src/dock/parts.rs`
- `crates/rf-app/src/dock/right.rs`
- `crates/rf-app/src/dock/start.rs`
- `crates/rf-app/src/dock/start_drag.rs`
- `crates/rf-app/src/dock/start_pane.rs`
- `crates/rf-app/src/dock/sys_menu.rs`
- `crates/rf-app/src/dock/tray_source.rs`
- `crates/rf-app/src/dock_page.rs`
- `crates/rf-app/src/donate.rs`
- `crates/rf-app/src/emoji_panel/view/clipboard.rs`
- `crates/rf-app/src/fast_start.rs`
- `crates/rf-app/src/ferry.rs`
- `crates/rf-app/src/folder_view.rs`
- `crates/rf-app/src/ftp_ask.rs`
- `crates/rf-app/src/glass.rs`
- `crates/rf-app/src/hyperdownload.rs`
- `crates/rf-app/src/hyperdrive/transfer/temp.rs`
- `crates/rf-app/src/i18n_en.rs`
- `crates/rf-app/src/icon_theme.rs`
- `crates/rf-app/src/installer.rs`
- `crates/rf-app/src/last_window.rs`
- `crates/rf-app/src/layouts.rs`
- `crates/rf-app/src/lib.rs`
- `crates/rf-app/src/linux_stubs.rs`
- `crates/rf-app/src/logfile.rs`
- `crates/rf-app/src/look/app.rs`
- `crates/rf-app/src/look/config.rs`
- `crates/rf-app/src/look/ipc.rs`
- `crates/rf-app/src/look/mod.rs`
- `crates/rf-app/src/look/trace.rs`
- `crates/rf-app/src/look/viewers/archive.rs`
- `crates/rf-app/src/look/viewers/markdown.rs`
- `crates/rf-app/src/look/viewers/pdf.rs`
- `crates/rf-app/src/look/viewers/rd_video.rs`
- `crates/rf-app/src/look/viewers/video.rs`
- `crates/rf-app/src/notices.rs`
- `crates/rf-app/src/open_rules_page.rs`
- `crates/rf-app/src/ops.rs`
- `crates/rf-app/src/organizer/auto.rs`
- `crates/rf-app/src/organizer/mod.rs`
- `crates/rf-app/src/picker.rs`
- `crates/rf-app/src/places.rs`
- `crates/rf-app/src/preview_trace.rs`
- `crates/rf-app/src/properties_view.rs`
- `crates/rf-app/src/quick_jump.rs`
- `crates/rf-app/src/quick_search.rs`
- `crates/rf-app/src/run_names.rs`
- `crates/rf-app/src/settings.rs`
- `crates/rf-app/src/settings_nav.rs`
- `crates/rf-app/src/settings_related.rs`
- `crates/rf-app/src/settings_view.rs`
- `crates/rf-app/src/sftp_ask.rs`
- `crates/rf-app/src/shell/cover.rs`
- `crates/rf-app/src/shell/desktop/args.rs`
- `crates/rf-app/src/shell/desktop/menus.rs`
- `crates/rf-app/src/shell/desktop/mod.rs`
- `crates/rf-app/src/shell/desktop/open.rs`
- `crates/rf-app/src/shell/desktop/source.rs`
- `crates/rf-app/src/shell/keylayer.rs`
- `crates/rf-app/src/shell/live.rs`
- `crates/rf-app/src/shell/lost_guard.rs`
- `crates/rf-app/src/shell/startup.rs`
- `crates/rf-app/src/shell/switcher/view.rs`
- `crates/rf-app/src/shell/taskbar_hide.rs`
- `crates/rf-app/src/shell/trayhost.rs`
- `crates/rf-app/src/snip/mod.rs`
- `crates/rf-app/src/state_api.rs`
- `crates/rf-app/src/status_center.rs`
- `crates/rf-app/src/suggest.rs`
- `crates/rf-app/src/taskbar_preview.rs`
- `crates/rf-app/src/theme_bundle.rs`
- `crates/rf-app/src/themes_market.rs`
- `crates/rf-app/src/thumb_cache.rs`
- `crates/rf-app/src/ui_stall.rs`
- `crates/rf-app/src/update_splash.rs`
- `crates/rf-app/src/video_thumb.rs`
- `crates/rf-app/src/video_thumb_helper.rs`
- `crates/rf-app/src/whats_new.rs`
- `crates/rf-app/src/workspace.rs`
- `crates/rf-archive/examples/extract_vs.rs`
- `crates/rf-archive/src/own.rs`
- `crates/rf-convert/src/doc_write.rs`
- `crates/rf-convert/src/pdf.rs`
- `crates/rf-convert/src/table.rs`
- `crates/rf-core/src/addrcmd.rs`
- `crates/rf-core/src/history.rs`
- `crates/rf-core/src/organize/plan.rs`
- `crates/rf-core/src/organize/safety.rs`
- `crates/rf-dialog/build.rs`
- `crates/rf-dialog/examples/print_pdf.rs`
- `crates/rf-dialog/examples/probe.rs`
- `crates/rf-dialog/src/ipc.rs`
- `crates/rf-dialog/src/lib.rs`
- `crates/rf-dialog/src/proto.rs`
- `crates/rf-elevate/build.rs`
- `crates/rf-elevate/src/lib.rs`
- `crates/rf-elevate/src/win.rs`
- `crates/rf-glass/src/crossproc.rs`
- `crates/rf-glass/src/engine.rs`
- `crates/rf-glass/src/rest.rs`
- `crates/rf-glass/src/reveal.rs`
- `crates/rf-glass/src/wgc.rs`
- `crates/rf-launcher/build.rs`
- `crates/rf-launcher/src/directlook.rs`
- `crates/rf-launcher/src/main.rs`
- `crates/rf-launcher/src/open.rs`
- `crates/rf-linux/src/gvfs.rs`
- `crates/rf-linux/src/lib.rs`
- `crates/rf-linux/src/platform.rs`
- `crates/rf-linux/src/stubs.rs`
- `crates/rf-linux/src/thumbnails.rs`
- `crates/rf-mac/src/lib.rs`
- `crates/rf-mac/src/updates.rs`
- `crates/rf-settings/src/lib.rs`
- `crates/rf-settings/src/merge.rs`
- `crates/rf-shellguard/build.rs`
- `crates/rf-shellguard/src/dryrun.rs`
- `crates/rf-shellguard/src/main.rs`
- `crates/rf-shellguard/src/messages.rs`
- `crates/rf-shellguard/src/paths.rs`
- `crates/rf-shellguard/src/runner_tests.rs`
- `crates/rf-shellguard/src/tbctl.rs`
- `crates/rf-shellguard/src/tbmodel.rs`
- `crates/rf-shellguard/src/win/procs.rs`
- `crates/rf-shellguard/src/win/session.rs`
- `crates/rf-shellguard/tests/dryrun_proof.rs`
- `crates/rf-win/examples/copy_bench.rs`
- `crates/rf-win/examples/dock_cost.rs`
- `crates/rf-win/examples/dock_say.rs`
- `crates/rf-win/examples/dockmenu_probe.rs`
- `crates/rf-win/examples/dragimage_probe.rs`
- `crates/rf-win/examples/handover_probe.rs`
- `crates/rf-win/examples/open_handover_probe.rs`
- `crates/rf-win/examples/popup_frame_probe.rs`
- `crates/rf-win/examples/recycle_bench.rs`
- `crates/rf-win/examples/search_vs.rs`
- `crates/rf-win/examples/shell_gaps_probe.rs`
- `crates/rf-win/examples/versions.rs`
- `crates/rf-win/examples/window_leak.rs`
- `crates/rf-win/src/activate.rs`
- `crates/rf-win/src/app_icon.rs`
- `crates/rf-win/src/bench.rs`
- `crates/rf-win/src/cliphist/listener.rs`
- `crates/rf-win/src/ctxmenu.rs`
- `crates/rf-win/src/cursor_blur.rs`
- `crates/rf-win/src/default_fm.rs`
- `crates/rf-win/src/default_fm_undo.rs`
- `crates/rf-win/src/desktop/cornerpatch.rs`
- `crates/rf-win/src/desktop/cover.rs`
- `crates/rf-win/src/desktop/explorer_icons.rs`
- `crates/rf-win/src/dialog_reg.rs`
- `crates/rf-win/src/dialogs.rs`
- `crates/rf-win/src/dnd.rs`
- `crates/rf-win/src/dock/attention.rs`
- `crates/rf-win/src/dock/band_backdrop.rs`
- `crates/rf-win/src/dock/corners.rs`
- `crates/rf-win/src/dock/gaps.rs`
- `crates/rf-win/src/dock/hyperisland/pipe.rs`
- `crates/rf-win/src/dock/iconload.rs`
- `crates/rf-win/src/dock/identity.rs`
- `crates/rf-win/src/dock/layout.rs`
- `crates/rf-win/src/dock/ownpins.rs`
- `crates/rf-win/src/dock/pins.rs`
- `crates/rf-win/src/dock/system.rs`
- `crates/rf-win/src/everything.rs`
- `crates/rf-win/src/explorer_catch.rs`
- `crates/rf-win/src/fileactions.rs`
- `crates/rf-win/src/folder_procs.rs`
- `crates/rf-win/src/ftp.rs`
- `crates/rf-win/src/git.rs`
- `crates/rf-win/src/git_program.rs`
- `crates/rf-win/src/handover.rs`
- `crates/rf-win/src/helper.rs`
- `crates/rf-win/src/holders.rs`
- `crates/rf-win/src/hotkey.rs`
- `crates/rf-win/src/internet_shortcut.rs`
- `crates/rf-win/src/lockers.rs`
- `crates/rf-win/src/look/hook.rs`
- `crates/rf-win/src/look/pdf.rs`
- `crates/rf-win/src/neighbours.rs`
- `crates/rf-win/src/ownfolder.rs`
- `crates/rf-win/src/package.rs`
- `crates/rf-win/src/pkgverbs.rs`
- `crates/rf-win/src/portable.rs`
- `crates/rf-win/src/preview_host.rs`
- `crates/rf-win/src/remote.rs`
- `crates/rf-win/src/removal.rs`
- `crates/rf-win/src/runcmd.rs`
- `crates/rf-win/src/settingscat.rs`
- `crates/rf-win/src/shell.rs`
- `crates/rf-win/src/shell_switch.rs`
- `crates/rf-win/src/shell_window.rs`
- `crates/rf-win/src/shellhost/appcmd.rs`
- `crates/rf-win/src/shellhost/input_panel.rs`
- `crates/rf-win/src/shellhost/minimized.rs`
- `crates/rf-win/src/shellhost/mode.rs`
- `crates/rf-win/src/shellhost/probe.rs`
- `crates/rf-win/src/shellhost/ready.rs`
- `crates/rf-win/src/shellhost/shellhook.rs`
- `crates/rf-win/src/single_instance.rs`
- `crates/rf-win/src/snip/clip.rs`
- `crates/rf-win/src/sound.rs`
- `crates/rf-win/src/sta.rs`
- `crates/rf-win/src/startup/gate.rs`
- `crates/rf-win/src/startup/system.rs`
- `crates/rf-win/src/statepipe.rs`
- `crates/rf-win/src/switcher/source.rs`
- `crates/rf-win/src/syncroots.rs`
- `crates/rf-win/src/taskbar_autohide.rs`
- `crates/rf-win/src/taskbar_hide.rs`
- `crates/rf-win/src/thumbs.rs`
- `crates/rf-win/src/toast_post.rs`
- `crates/rf-win/src/toasts/mod.rs`
- `crates/rf-win/src/tray.rs`
- `crates/rf-win/src/trayhost/relay.rs`
- `crates/rf-win/src/trayhost/win.rs`
- `crates/rf-win/src/vfiles.rs`
- `crates/rf-win/src/weather.rs`
- `crates/rf-win/src/window.rs`
- `crates/rf-win/src/winkey/remote.rs`

**b-tec artwork** (10)

- `crates/rf-app/assets/directlook-small.svg`
- `crates/rf-app/assets/directlook.ico`
- `crates/rf-app/assets/directlook.svg`
- `crates/rf-app/assets/rustyfiles-small.svg`
- `crates/rf-app/assets/rustyfiles-wordmark.svg`
- `crates/rf-app/assets/rustyfiles.ico`
- `crates/rf-app/assets/rustyfiles.png`
- `crates/rf-app/assets/rustyfiles.svg`
- `crates/rf-app/assets/splash.gif`
- `crates/rf-app/assets/splash.webp`

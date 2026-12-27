//! The portable copy keeps its settings next to itself.
//!
//! WHY (issue 71: "The portable version should save the settings in the same folder as the executable and not inside the system's
//! AppData/Roaming folder"). Velopack's portable zip is a folder with `Update.exe`, a `.portable` file, and the program in `current\`;
//! an update replaces `current\` and nothing else. bFile data lives in `BFILE_DATA` beside `current\`: it moves with the folder (a USB
//! stick, another PC) and survives updates.
//!
//! bFile: no installed settings or sibling-version data is imported. A missing marker never opts into AppData.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// bFile: `<root>/current/app.exe` uses `<root>/BFILE_DATA`; a standalone build uses its own adjacent folder.
/// Keep the upstream signature for callers; isolation does not depend on a removable marker.
pub fn data_dir_for(exe: &Path, _is_file: &dyn Fn(&Path) -> bool) -> Option<PathBuf> {
    let current = exe.parent()?;
    let root = if current.file_name().is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case("current")) {
        current.parent()?
    } else {
        current
    };
    Some(root.join("BFILE_DATA"))
}

/// bFile: retain the portable destination on write failure, never fall back to the installed profile.
pub fn data_dir() -> Option<PathBuf> {
    static DIR: OnceLock<Option<PathBuf>> = OnceLock::new();
    DIR.get_or_init(|| {
        let exe = std::env::current_exe().ok()?;
        // bFile: retain the explicit upstream test/benchmark override; no implicit profile lookup.
        let dir = std::env::var_os("RUSTYFILES_CONFIG_DIR").filter(|d| !d.is_empty())
            .map(PathBuf::from).or_else(|| data_dir_for(&exe, &|p| p.is_file()))?;
        let _ = std::fs::create_dir_all(&dir);
        Some(dir)
    })
    .clone()
}

/// bFile: internal scratch files stay with this copy, including archive extraction and virtual drops.
pub fn temp_dir() -> PathBuf {
    let dir = data_dir().expect("bFile: executable data folder unavailable").join("temp");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

/// The portable copy's own launcher, `<root>\rustyfiles.exe`: Velopack's stub beside `current\`, which an update leaves where it is.
/// `None` for an installed copy, or a portable folder without one.
pub fn launcher() -> Option<PathBuf> {
    data_dir()?;
    let exe = std::env::current_exe().ok()?;
    let stub = exe.parent()?.parent()?.join(exe.file_name()?);
    stub.is_file().then_some(stub)
}

/// Gives a window of the portable copy what the taskbar pins: the launcher ([`launcher`]), not the running program.
///
/// WHY (issue 184: "with each update the pinning goes away", on the portable copy). A pinned window is pinned as its program,
/// `current\rustyfiles.exe`; an update replaces `current\`, and Windows drops a pin whose file went away. The installed copy has
/// Velopack's Start menu shortcut, which the taskbar pins instead (same AppUserModelID); the portable copy has none. With the
/// window's relaunch command set to the launcher, the pin is a shortcut to the launcher, which every update keeps.
pub fn mark_window(hwnd: isize, app_id: &str) {
    let Some(stub) = launcher() else { return };
    let Ok(exe) = std::env::current_exe() else { return };
    use windows::Win32::Foundation::HWND;
    use windows::Win32::Storage::EnhancedStorage::{
        PKEY_AppUserModel_ID, PKEY_AppUserModel_RelaunchCommand, PKEY_AppUserModel_RelaunchDisplayNameResource,
        PKEY_AppUserModel_RelaunchIconResource,
    };
    use windows::Win32::System::Com::StructuredStorage::PROPVARIANT;
    use windows::Win32::UI::Shell::PropertiesSystem::{IPropertyStore, SHGetPropertyStoreForWindow};
    let command = format!("\"{}\"", stub.display());
    let icon = format!("{},0", exe.display());
    let set = || -> windows::core::Result<()> {
        let store: IPropertyStore = unsafe { SHGetPropertyStoreForWindow(HWND(hwnd as *mut _))? };
        unsafe {
            store.SetValue(&PKEY_AppUserModel_ID, &PROPVARIANT::from(app_id))?;
            store.SetValue(&PKEY_AppUserModel_RelaunchCommand, &PROPVARIANT::from(command.as_str()))?;
            store.SetValue(&PKEY_AppUserModel_RelaunchDisplayNameResource, &PROPVARIANT::from("rustyfiles"))?;
            store.SetValue(&PKEY_AppUserModel_RelaunchIconResource, &PROPVARIANT::from(icon.as_str()))?;
            store.Commit()
        }
    };
    if let Err(e) = set() {
        log::warn!("portable: the window's relaunch command could not be set: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn portable_data_is_beside_current_even_without_a_marker() {
        let exe = Path::new("bundle/current/rustyfiles.exe");
        assert_eq!(data_dir_for(exe, &|_| false), Some(PathBuf::from("bundle/BFILE_DATA")));
        assert_eq!(data_dir_for(exe, &|_| true), Some(PathBuf::from("bundle/BFILE_DATA")));
        assert_eq!(data_dir_for(Path::new("bundle/CURRENT/rustyfiles.exe"), &|_| false), Some(PathBuf::from("bundle/BFILE_DATA")));
    }

    #[test]
    fn standalone_build_is_also_isolated() {
        assert_eq!(data_dir_for(Path::new("build/rustyfiles.exe"), &|_| false), Some(PathBuf::from("build/BFILE_DATA")));
    }
}

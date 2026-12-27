// bFile: real recycle orchestration, fake shell responses; no shell delete or registry writes.
use super::*;
use crate::organize::BinSettings;
use std::cell::{Cell, RefCell};

thread_local! {
    pub(super) static BIN_SETTINGS: Cell<Option<BinSettings>> = const { Cell::new(None) };
}

struct Fixture(PathBuf);
impl Fixture {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("bfile-{name}-{}", std::process::id()));
        std::fs::create_dir(&path).unwrap();
        // The production preflight applies to fixed local drives, not UNC/removable drives.
        assert!(crate::organize::on_fixed_drive(&path), "run on a fixed local Windows temp drive");
        BIN_SETTINGS.with(|s| s.set(Some(BinSettings { disabled: false, max_bytes: Some(95 << 30), drive_bytes: 1 << 40 })));
        Self(path)
    }
    fn file(&self, name: &str) -> PathBuf {
        let p = self.0.join(name);
        std::fs::write(&p, b"keep").unwrap();
        p
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        BIN_SETTINGS.with(|s| s.set(None));
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn sparse(p: &Path, size: u64) {
    use std::os::windows::io::AsRawHandle;
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::System::{IO::DeviceIoControl, Ioctl::FSCTL_SET_SPARSE};
    let f = std::fs::OpenOptions::new().write(true).open(p).unwrap();
    let mut returned = 0;
    unsafe { DeviceIoControl(HANDLE(f.as_raw_handle()), FSCTL_SET_SPARSE, None, 0, None, 0, Some(&mut returned), None) }.unwrap();
    f.set_len(size).unwrap();
}

#[test]
fn bfile_issue_4604_oversize_never_enters_unattended_engine_pass() {
    let f = Fixture::new("4604");
    let small = f.file("small");
    let big = f.file("150gb-sparse");
    sparse(&big, 150 << 30);
    let t = quiet_tracker();
    let calls = RefCell::new(Vec::new());
    // Test all-oversized too: no empty unattended shell pass may prevent the question.
    for paths in [vec![small.clone(), big.clone()], vec![big.clone()]] {
        calls.borrow_mut().clear();
        let ok = recycle_asking(&paths, &t, |items, ask| {
            calls.borrow_mut().push((items.to_vec(), ask));
            assert!(!items.is_empty());
            assert!(ask || !items.contains(&big), "oversize must be removed BEFORE the engine sees the batch");
            Ok(!ask) // declining the permanent-delete question
        }).unwrap();
        assert!(!ok);
        assert_eq!(calls.borrow().last(), Some(&(vec![big.clone()], true)));
        assert!(!t.spare_unrecyclable.load(Ordering::Relaxed));
        assert_eq!(std::fs::metadata(&big).unwrap().len(), 150 << 30);
        assert_eq!(std::fs::read(&small).unwrap(), b"keep");
    }
    // Byte boundaries remain 64-bit; no truncation around 4 GiB or at the maximum.
    let limits = BinSettings { disabled: false, max_bytes: Some(95 << 30), drive_bytes: 1 << 40 };
    assert!(crate::organize::bin_accepts(limits, 95 << 30));
    assert!(!crate::organize::bin_accepts(limits, (95 << 30) + 1));
    assert!(!crate::organize::bin_accepts(limits, u64::MAX));
    assert!(!crate::organize::bin_accepts(BinSettings { disabled: true, ..limits }, 1));
}

#[test]
fn bfile_recycle_error_or_cancel_never_starts_spared_delete() {
    let f = Fixture::new("recycle-stop");
    let small = f.file("small");
    let big = f.file("large");
    // Small deterministic files exercise the same real size preflight.
    BIN_SETTINGS.with(|s| s.set(Some(BinSettings { max_bytes: Some(4), ..BinSettings::default() })));
    std::fs::write(&big, b"too large").unwrap();
    for fail in [false, true] {
        let t = quiet_tracker();
        let calls = Cell::new(0);
        let result = recycle_asking(&[small.clone(), big.clone()], &t, |items, ask| {
            calls.set(calls.get() + 1);
            assert!(!ask && items == [small.clone()]);
            if fail { anyhow::bail!("injected engine I/O failure"); }
            t.cancel.store(true, Ordering::Relaxed);
            Ok(false)
        });
        assert!(if fail { result.is_err() } else { matches!(result, Ok(false)) });
        assert_eq!(calls.get(), 1);
        assert!(!t.spare_unrecyclable.load(Ordering::Relaxed));
        assert_eq!(std::fs::read(&big).unwrap(), b"too large");
    }
}

#[test]
fn bfile_refused_engine_item_is_only_retried_with_confirmation() {
    let f = Fixture::new("recycle-refused");
    let p = f.file("keep");
    let t = quiet_tracker();
    let calls = RefCell::new(Vec::new());
    assert!(!recycle_asking(std::slice::from_ref(&p), &t, |items, ask| {
        calls.borrow_mut().push(ask);
        assert_eq!(items, [p.clone()]);
        if !ask { t.unrecyclable.lock().unwrap().push(p.clone()); }
        Ok(!ask)
    }).unwrap());
    assert_eq!(*calls.borrow(), [false, true]);
    assert_eq!(std::fs::read(p).unwrap(), b"keep");
}

#[test]
#[ignore = "Attended disposable Windows VM only; inspect and restore first item manually"]
fn bfile_shell_recycle_vs_erase() {
    let f = Fixture::new("attended");
    BIN_SETTINGS.with(|s| s.set(None)); // real system policy, not the oversize fixture
    let first = f.file("bfile-restore-me.txt");
    let second = f.file("bfile-permanent.txt");
    println!("Disposable fixtures: {first:?} {second:?}");
    assert!(delete(std::slice::from_ref(&first), false).unwrap());
    assert!(!first.exists());
    assert!(delete(std::slice::from_ref(&second), true).unwrap());
    assert!(!second.exists());
    println!("Inspect the bin and restore the first item to another folder; second must be absent.");
}

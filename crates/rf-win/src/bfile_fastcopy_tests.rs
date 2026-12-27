// bFile: regressions use private upstream primitives, not the rejected portable implementation.
use super::*;
use std::sync::atomic::AtomicBool;

struct Fixture(PathBuf);
impl Fixture {
    fn new(name: &str) -> Self {
        let p = std::env::temp_dir().join(format!("bfile-copy-{name}-{}", std::process::id()));
        std::fs::create_dir(&p).unwrap();
        Self(p)
    }
}
impl Drop for Fixture {
    fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
}
fn tracker() -> Tracker {
    Tracker::new(Box::new(|_, _, _| {}), Arc::new(AtomicBool::new(false)))
}
fn run(t: &Tracker) -> Run<'_> {
    Run { tracker: t, tag: "bfile-test".into(), restartable: false, total: 1, done: AtomicU64::new(0), cancel: AtomicI32::new(0), clock: Mutex::new((Instant::now(), 0)), last_report: Mutex::new(Instant::now()) }
}
fn job(src: &Path, dst: &Path, replace: bool) -> Job {
    Job { src: src.into(), dst: dst.into(), size: std::fs::metadata(src).unwrap().len(), op: Op::Copy, replace, resume: false }
}

#[test]
fn bfile_locked_destination_preserves_both_files_and_cleans_staged_copy() {
    use std::os::windows::fs::OpenOptionsExt;
    let f = Fixture::new("locked");
    let (src, dst) = (f.0.join("source"), f.0.join("destination"));
    std::fs::write(&src, b"new bytes").unwrap();
    std::fs::write(&dst, b"original bytes").unwrap();
    let held = std::fs::OpenOptions::new().read(true).share_mode(0).open(&dst).unwrap();
    let t = tracker();
    let r = run(&t);
    assert!(run_job(&job(&src, &dst, true), &r).is_err());
    drop(held);
    assert_eq!(std::fs::read(&src).unwrap(), b"new bytes");
    assert_eq!(std::fs::read(&dst).unwrap(), b"original bytes");
    assert!(!part_name(&dst, &r.tag).exists(), "failed final swap must remove the staged copy");
    assert_eq!(std::fs::read_dir(&f.0).unwrap().count(), 2);
}

#[test]
fn bfile_missing_source_does_not_replace_destination() {
    let f = Fixture::new("missing");
    let (src, dst) = (f.0.join("source"), f.0.join("destination"));
    std::fs::write(&dst, b"original").unwrap();
    let j = Job { src, dst: dst.clone(), size: 32, op: Op::Copy, replace: true, resume: false };
    let t = tracker();
    let r = run(&t);
    assert!(run_job(&j, &r).is_err());
    assert_eq!(std::fs::read(&dst).unwrap(), b"original");
    assert!(!part_name(&dst, &r.tag).exists());
}

#[test]
fn bfile_collision_and_rename_never_overwrite_without_replace() {
    let f = Fixture::new("collision");
    let (src, dst) = (f.0.join("source"), f.0.join("destination"));
    std::fs::write(&src, b"new").unwrap();
    std::fs::write(&dst, b"old").unwrap();
    let t = tracker();
    let r = run(&t);
    assert!(run_job(&job(&src, &dst, false), &r).is_err());
    assert!(move_into_place(&src, &dst, false).is_err());
    assert_eq!(std::fs::read(&src).unwrap(), b"new");
    assert_eq!(std::fs::read(&dst).unwrap(), b"old");
    let renamed = f.0.join("renamed");
    move_into_place(&src, &renamed, false).unwrap();
    assert!(!src.exists());
    assert_eq!(std::fs::read(renamed).unwrap(), b"new");
}

#[test]
fn bfile_copy_over_260_characters_preserves_source() {
    let f = Fixture::new("long");
    let mut dir = f.0.clone();
    for _ in 0..6 { dir.push("a".repeat(50)); }
    std::fs::create_dir_all(&dir).unwrap();
    let (src, dst) = (dir.join("source"), dir.join("destination"));
    assert!(dst.as_os_str().len() > 260);
    std::fs::write(&src, b"long path data").unwrap();
    let t = tracker();
    run_job(&job(&src, &dst, false), &run(&t)).unwrap();
    assert_eq!(std::fs::read(&src).unwrap(), std::fs::read(&dst).unwrap());
}

#[test]
fn bfile_copy_as_path_escape_is_rejected_by_upstream_name_guard() {
    for name in ["", ".", "..", "../escape", r"..\escape", r"C:\escape", "file:stream", " name", "name "] {
        assert!(!plain_name(name), "{name:?}");
    }
    assert!(plain_name("ordinary file.txt"));
}

#[test]
fn bfile_midstream_cancel_preserves_replacement_and_removes_partial() {
    let f = Fixture::new("midstream-cancel");
    let (src, dst) = (f.0.join("source"), f.0.join("destination"));
    std::fs::write(&src, vec![0x5a; 16 << 20]).unwrap();
    std::fs::write(&dst, b"original").unwrap();
    let cancel = Arc::new(AtomicBool::new(false));
    let flag = cancel.clone();
    let t = Tracker::new(Box::new(move |_, progress, _| {
        if progress > 0 { flag.store(true, Ordering::Relaxed); }
    }), cancel.clone());
    let mut r = run(&t);
    r.total = 16 << 20;
    // Force the first chunk to report; cancellation is callback-driven, not a timing race.
    r.last_report = Mutex::new(Instant::now() - Duration::from_secs(1));
    assert!(run_job(&job(&src, &dst, true), &r).is_err());
    assert!(cancel.load(Ordering::Relaxed), "must cancel after copying has started");
    assert_eq!(std::fs::read(&dst).unwrap(), b"original");
    assert_eq!(std::fs::metadata(&src).unwrap().len(), 16 << 20);
    assert!(!part_name(&dst, &r.tag).exists(), "CopyFile2 cancellation must remove its partial output");
}

thread_local! {
    pub(super) static DISK_FULL: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[test]
fn bfile_disk_full_preserves_original_then_confirmed_overwrite_succeeds() {
    let f = Fixture::new("space");
    let (src, dst) = (f.0.join("source"), f.0.join("destination"));
    std::fs::write(&src, b"new").unwrap();
    std::fs::write(&dst, b"old").unwrap();
    let t = tracker();
    let r = run(&t);
    let j = job(&src, &dst, true);
    DISK_FULL.with(|flag| flag.set(true));
    assert_eq!(run_job(&j, &r).unwrap_err().code(), windows::core::HRESULT::from_win32(112));
    assert_eq!(std::fs::read(&src).unwrap(), b"new");
    assert_eq!(std::fs::read(&dst).unwrap(), b"old");
    assert!(!part_name(&dst, &r.tag).exists());
    run_job(&j, &r).unwrap();
    assert_eq!(std::fs::read(&dst).unwrap(), b"new");
}

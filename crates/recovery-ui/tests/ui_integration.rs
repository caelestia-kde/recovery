use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use recovery_core::context::try_acquire_instance_lock;

const BIN: &str = env!("CARGO_BIN_EXE_caelestia-recovery");
static COUNTER: AtomicU64 = AtomicU64::new(0);

struct TempDir(PathBuf);

impl TempDir {
    fn new(label: &str) -> Result<Self, std::io::Error> {
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "caelestia-recovery-ui-it-{label}-{}-{id}",
            std::process::id()
        ));
        if dir.exists() {
            fs::remove_dir_all(&dir)?;
        }
        fs::create_dir_all(&dir)?;
        Ok(Self(dir))
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn cli_help_prints_usage_and_exits_zero() -> Result<(), Box<dyn std::error::Error>> {
    for flag in ["-h", "--help"] {
        let out = Command::new(BIN).arg(flag).output()?;
        assert!(out.status.success(), "{flag} should succeed");
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(stdout.contains("Usage: caelestia-recovery [--auto]"));
    }
    Ok(())
}

#[test]
fn cli_rejects_unknown_option() -> Result<(), Box<dyn std::error::Error>> {
    let out = Command::new(BIN).arg("--bogus").output()?;
    assert!(!out.status.success(), "unknown flag must fail");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("unknown option: --bogus"));
    Ok(())
}

#[test]
fn auto_mode_exits_zero_when_instance_lock_is_already_held()
-> Result<(), Box<dyn std::error::Error>> {
    let tmp = TempDir::new("lock-held")?;
    let rt = tmp.path().join("rt");
    let private_dir = rt.join("caelestia");
    let _lock = try_acquire_instance_lock(&private_dir)?;
    assert!(_lock.is_some());

    let out = Command::new(BIN)
        .arg("--auto")
        .env("XDG_RUNTIME_DIR", &rt)
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("DISPLAY")
        .output()?;
    assert!(
        out.status.success(),
        "held lock should exit 0 without opening a window"
    );
    Ok(())
}

#[test]
fn auto_mode_rejects_symlinked_private_runtime_dir() -> Result<(), Box<dyn std::error::Error>> {
    let tmp = TempDir::new("symlink-rt")?;
    let rt = tmp.path().join("rt");
    let real = tmp.path().join("real");
    fs::create_dir_all(&rt)?;
    fs::create_dir_all(&real)?;
    symlink(&real, rt.join("caelestia"))?;

    let out = Command::new(BIN)
        .arg("--auto")
        .env("XDG_RUNTIME_DIR", &rt)
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("DISPLAY")
        .output()?;
    assert!(!out.status.success(), "symlinked runtime dir must fail");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("single-instance recovery lock") || stderr.contains("symlink"));
    Ok(())
}

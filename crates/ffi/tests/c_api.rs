//! Compiles `smoke.c` against the generated header and the static library, then runs it.
//! Unix only; needs a C compiler (`cc`). Also checks the header is up to date when cbindgen
//! is installed.

use std::path::PathBuf;
use std::process::Command;

fn manifest_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Finds the most recently built static library: `cargo test` builds it under
/// `target/<profile>/build/lockbox-ffi/*/out/` and does not always refresh `target/<profile>/`.
fn static_lib() -> Option<PathBuf> {
    let name = if cfg!(windows) { "lockbox_ffi.lib" } else { "liblockbox_ffi.a" };
    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| manifest_dir().join("../../target"));
    let profile = target.join(if cfg!(debug_assertions) { "debug" } else { "release" });
    let mut candidates = vec![profile.join(name)];
    if let Ok(dirs) = std::fs::read_dir(profile.join("build/lockbox-ffi")) {
        candidates.extend(dirs.flatten().map(|d| d.path().join("out").join(name)));
    }
    candidates
        .into_iter()
        .filter_map(|p| Some((p.metadata().ok()?.modified().ok()?, p)))
        .max()
        .map(|(_, p)| p)
}

#[cfg(unix)]
#[test]
fn c_smoke_test() {
    let Some(lib) = static_lib() else {
        eprintln!("skipping: static library not found (build with `cargo build -p lockbox-ffi` first)");
        return;
    };
    let tmp = tempfile::tempdir().unwrap();
    let exe = tmp.path().join("smoke");
    let mut cc = Command::new(std::env::var("CC").unwrap_or_else(|_| "cc".into()));
    cc.args(["-std=c99", "-Wall", "-Werror", "-o"]).arg(&exe);
    cc.arg(manifest_dir().join("tests/smoke.c")).arg("-I").arg(manifest_dir().join("include")).arg(&lib);
    cc.args(["-lpthread", "-ldl", "-lm"]);
    let out = cc.output().expect("a C compiler (cc) is needed for this test");
    assert!(out.status.success(), "cc failed: {}", String::from_utf8_lossy(&out.stderr));
    std::fs::create_dir(tmp.path().join("out")).unwrap();
    let run = Command::new(&exe).arg(tmp.path()).output().unwrap();
    assert!(run.status.success(), "smoke failed: {}", String::from_utf8_lossy(&run.stderr));
}

#[test]
fn header_is_up_to_date() {
    let dir = manifest_dir();
    let tmp = tempfile::tempdir().unwrap();
    let fresh = tmp.path().join("lockbox.h");
    let status = Command::new("cbindgen")
        .current_dir(&dir)
        .args(["--config", "cbindgen.toml", "--output"])
        .arg(&fresh)
        .status();
    match status {
        Ok(s) if s.success() => {
            let committed = std::fs::read_to_string(dir.join("include/lockbox.h")).unwrap();
            assert_eq!(
                committed,
                std::fs::read_to_string(&fresh).unwrap(),
                "include/lockbox.h is stale: run `cbindgen --config cbindgen.toml --output include/lockbox.h` in crates/ffi"
            );
        }
        _ => eprintln!("skipping: cbindgen not installed"),
    }
}

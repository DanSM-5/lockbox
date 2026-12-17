//! End-to-end tests of the `lockbox` binary.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

fn lockbox(dir: &Path, args: &[&str], env: &[(&str, &str)]) -> Output {
    let mut c = Command::new(env!("CARGO_BIN_EXE_lockbox"));
    c.args(args).current_dir(dir);
    for (k, v) in env {
        c.env(k, v);
    }
    c.output().unwrap()
}

fn ok(o: &Output) -> String {
    assert!(o.status.success(), "stderr: {}", String::from_utf8_lossy(&o.stderr));
    String::from_utf8(o.stdout.clone()).unwrap()
}

#[test]
fn keygen_lock_list_unlock() {
    let tmp = tempfile::tempdir().unwrap();
    let d = tmp.path();
    fs::create_dir(d.join("docs")).unwrap();
    fs::write(d.join("docs/a.txt"), "alpha").unwrap();

    ok(&lockbox(d, &["keygen", "-o", "me.key"], &[]));
    let pubkey = ok(&lockbox(d, &["pubkey", "me.key"], &[])).trim().to_owned();
    assert!(pubkey.starts_with("age1pq1"));

    let out = ok(&lockbox(d, &["lock", "-r", &pubkey, "-c", "xz", "docs"], &[]));
    assert_eq!(out.trim(), "docs.tar.xz.age");

    let inspect = ok(&lockbox(d, &["inspect", "docs.tar.xz.age"], &[]));
    assert!(inspect.contains("opens with: a secret key"));

    let listing = ok(&lockbox(d, &["list", "-i", "me.key", "docs.tar.xz.age"], &[]));
    assert!(listing.contains("5  docs/a.txt"), "{listing}");

    fs::create_dir(d.join("out")).unwrap();
    let items = ok(&lockbox(d, &["unlock", "-i", "me.key", "-C", "out", "docs.tar.xz.age"], &[]));
    assert!(items.trim().ends_with("docs"));
    assert_eq!(fs::read_to_string(d.join("out/docs/docs/a.txt")).unwrap(), "alpha");
}

#[test]
fn passphrases_and_protected_keys() {
    let tmp = tempfile::tempdir().unwrap();
    let d = tmp.path();
    fs::write(d.join("note.txt"), "secret note").unwrap();
    let pass = [("LOCKBOX_PASSPHRASE", "hunter2")];
    ok(&lockbox(d, &["lock", "-p", "-o", "n.tar.gz.age", "note.txt"], &pass));
    let wrong = lockbox(d, &["list", "-p", "n.tar.gz.age"], &[("LOCKBOX_PASSPHRASE", "nope")]);
    assert_eq!(wrong.status.code(), Some(6)); // WrongPassphrase
    ok(&lockbox(d, &["unlock", "-p", "--here", "n.tar.gz.age"], &pass));
    assert_eq!(fs::read_to_string(d.join("note (2).txt")).unwrap(), "secret note");

    let kp = [("LOCKBOX_KEY_PASSPHRASE", "keypass")];
    ok(&lockbox(d, &["keygen", "--protect", "-o", "p.key"], &kp));
    assert!(fs::read_to_string(d.join("p.key")).unwrap().starts_with("-----BEGIN AGE ENCRYPTED FILE-----"));
    let pk = ok(&lockbox(d, &["pubkey", "p.key"], &kp)).trim().to_owned();
    assert!(!lockbox(d, &["pubkey", "p.key"], &[]).status.success());
    ok(&lockbox(d, &["lock", "-r", &pk, "-o", "k.tar.age", "-c", "none", "note.txt"], &[]));
    ok(&lockbox(d, &["list", "-i", "p.key", "k.tar.age"], &kp));
}

#[test]
fn usage_errors() {
    let tmp = tempfile::tempdir().unwrap();
    let d = tmp.path();
    assert_eq!(lockbox(d, &["lock"], &[]).status.code(), Some(64));
    assert_eq!(lockbox(d, &["frobnicate"], &[]).status.code(), Some(64));
    assert_eq!(lockbox(d, &["lock", "-c", "zip", "x"], &[]).status.code(), Some(64));
    assert!(ok(&lockbox(d, &["--help"], &[])).contains("USAGE"));
}

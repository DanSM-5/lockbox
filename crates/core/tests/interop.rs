//! The promise of D-003: files Lockbox writes open with the standard `age` + `tar` tools, and
//! files those tools write open with Lockbox. Skipped (with a message) when the tools are not
//! installed; `nix-shell` provides them.

mod common;

use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};

use common::*;
use lockbox_core::keys::{self, KeyKind};
use lockbox_core::*;

fn tools_available() -> bool {
    let ok = which("age") && which("tar") && which("xz") && which("zstd") && which("bzip2") && which("gzip");
    if !ok {
        eprintln!("skipping interop test: age, tar, gzip, xz, zstd or bzip2 not installed (run in nix-shell)");
    }
    ok
}

fn tar_flag(c: Compression) -> &'static str {
    match c {
        Compression::None => "",
        Compression::Gzip => "--gzip",
        Compression::Xz => "--xz",
        Compression::Zstd => "--zstd",
        Compression::Bzip2 => "--bzip2",
    }
}

fn sh(script: &str, dir: &Path) {
    let out = Command::new("sh").arg("-c").arg(script).current_dir(dir).stderr(Stdio::piped()).output().unwrap();
    assert!(out.status.success(), "`{script}` failed: {}", String::from_utf8_lossy(&out.stderr));
}

#[test]
fn lockbox_files_open_with_age_and_tar() {
    if !tools_available() {
        return;
    }
    let tmp = tempfile::tempdir().unwrap();
    let src = sample_tree(tmp.path());
    for kind in [KeyKind::PostQuantum, KeyKind::Classic] {
        let pair = keys::generate(kind).unwrap();
        let key_file = tmp.path().join(format!("key-{}.txt", kind.name()));
        fs::write(&key_file, pair.identity.expose_secret()).unwrap();
        for c in Compression::ALL {
            let name = naming::locked_file_name(&format!("x-{}", kind.name()), c, "age");
            let out = tmp.path().join(&name);
            let mut o = LockOptions::new(vec![src.clone()], out, EncryptKey::Recipients(vec![pair.recipient.clone()]));
            o.compression = c;
            lock(&o, &()).unwrap();

            let dest = tmp.path().join(format!("cli-{}-{c}", kind.name()));
            fs::create_dir(&dest).unwrap();
            sh(
                &format!(
                    "age -d -i '{}' '{name}' | tar -x {} -C '{}' -f -",
                    key_file.display(),
                    tar_flag(c),
                    dest.display()
                ),
                tmp.path(),
            );
            assert_eq!(snapshot(&dest.join("Family Photos")), snapshot(&src), "{} {c}", kind.name());
        }
    }
}

#[test]
fn age_and_tar_files_open_with_lockbox() {
    if !tools_available() {
        return;
    }
    let tmp = tempfile::tempdir().unwrap();
    let src = sample_tree(tmp.path());
    // age-keygen's own key format (and -pq) must be accepted by Lockbox too.
    sh("age-keygen -pq -o cli-key.txt 2>/dev/null && age-keygen -y cli-key.txt > cli-key.pub", tmp.path());
    let identity = secret(&fs::read_to_string(tmp.path().join("cli-key.txt")).unwrap());
    for c in Compression::ALL {
        let file = format!("cli-{c}.age");
        sh(
            &format!("tar -c {} -f - 'Family Photos' | age -R cli-key.pub -o '{file}'", tar_flag(c)),
            tmp.path(),
        );
        let dest = tmp.path().join(format!("lb-{c}"));
        fs::create_dir(&dest).unwrap();
        let r = unlock(
            &UnlockOptions::new(tmp.path().join(&file), dest, DecryptKey::Identities(vec![identity.clone()])),
            &(),
        )
        .unwrap();
        assert_eq!(snapshot(&r.output.join("Family Photos")), snapshot(&src), "{c}");
    }
}

/// D-035: a key transfer is a plain age passphrase file, so `age -d` opens it with the code as
/// shown. age reads passphrases only from a terminal, so it runs under `script` (util-linux).
#[test]
fn key_transfers_open_with_age() {
    if !which("age") || !which("script") {
        eprintln!("skipping transfer interop test: age or script not installed (run in nix-shell)");
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let kp = keys::generate(KeyKind::PostQuantum).unwrap();
    let code = share::new_transfer_code().unwrap();
    fs::write(dir.path().join("t.age"), share::seal_transfer(&kp.identity, &code).unwrap()).unwrap();
    sh(
        &format!("(sleep 1; printf '%s\\n' '{}') | script -qec 'age -d -o out.txt t.age' /dev/null >/dev/null", code.expose_secret()),
        dir.path(),
    );
    let out = SecretString::from(fs::read_to_string(dir.path().join("out.txt")).unwrap());
    assert_eq!(keys::recipient_of(&out).unwrap(), kp.recipient);
}

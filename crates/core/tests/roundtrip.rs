//! Lock → unlock round trips and the failure modes users can hit.

mod common;

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use common::*;
use lockbox_core::keys::{self, KeyKind};
use lockbox_core::*;

fn lock_with(inputs: Vec<PathBuf>, out: PathBuf, key: EncryptKey, c: Compression) -> Result<LockSummary> {
    let mut o = LockOptions::new(inputs, out, key);
    o.compression = c;
    lock(&o, &())
}

#[test]
fn every_compression_roundtrips_with_post_quantum_keys() {
    let tmp = tempfile::tempdir().unwrap();
    let src = sample_tree(tmp.path());
    let pair = keys::generate(KeyKind::PostQuantum).unwrap();
    for c in Compression::ALL {
        let out = tmp.path().join(naming::locked_file_name("photos", c, "age"));
        let summary = lock_with(vec![src.clone()], out.clone(), EncryptKey::Recipients(vec![pair.recipient.clone()]), c).unwrap();
        assert_eq!(summary.output, out);
        assert_eq!(summary.files, 5);

        let dest = tmp.path().join(format!("dest-{c}"));
        fs::create_dir(&dest).unwrap();
        let r = unlock(&UnlockOptions::new(out, dest.clone(), DecryptKey::Identities(vec![pair.identity.clone()])), &()).unwrap();
        assert_eq!(r.output, dest.join("photos"), "{c}");
        assert_eq!(names(&dest), ["photos"], "no staging folder left behind ({c})");
        assert_eq!(snapshot(&r.output.join("Family Photos")), snapshot(&src), "{c}");
        assert!(r.report.warnings.is_empty(), "{:?}", r.report.warnings);
    }
}

#[test]
fn passphrase_roundtrip_and_wrong_passphrase() {
    let tmp = tempfile::tempdir().unwrap();
    let src = sample_tree(tmp.path());
    let out = tmp.path().join("p.tar.xz.age");
    lock_with(vec![src.clone()], out.clone(), EncryptKey::Passphrase(secret("open sesame")), Compression::Xz).unwrap();

    let info = inspect(&out).unwrap();
    assert_eq!(info.requirement, KeyRequirement::Passphrase);
    assert_eq!(info.protocol, Protocol::Age);

    let dest = tmp.path().join("dest");
    fs::create_dir(&dest).unwrap();
    let err = unlock(&UnlockOptions::new(out.clone(), dest.clone(), DecryptKey::Passphrase(secret("nope"))), &()).unwrap_err();
    assert!(matches!(err, Error::WrongPassphrase), "{err:?}");
    assert!(names(&dest).is_empty());

    let r = unlock(&UnlockOptions::new(out, dest.clone(), DecryptKey::Passphrase(secret("open sesame"))), &()).unwrap();
    assert_eq!(snapshot(&r.output.join("Family Photos")), snapshot(&src));
}

#[test]
fn recovery_key_can_open_too_and_strangers_cannot() {
    let tmp = tempfile::tempdir().unwrap();
    let src = sample_tree(tmp.path());
    let mom = keys::generate(KeyKind::PostQuantum).unwrap();
    let family = keys::generate(KeyKind::PostQuantum).unwrap();
    let stranger = keys::generate(KeyKind::PostQuantum).unwrap();
    let out = tmp.path().join("x.tar.gz.age");
    lock_with(vec![src], out.clone(), EncryptKey::Recipients(vec![mom.recipient.clone(), family.recipient.clone()]), Compression::Gzip).unwrap();
    assert_eq!(inspect(&out).unwrap().requirement, KeyRequirement::Identity);

    for (who, ok) in [(&mom, true), (&family, true), (&stranger, false)] {
        let res = list(&out, &DecryptKey::Identities(vec![who.identity.clone()]), &());
        assert_eq!(res.is_ok(), ok);
        if !ok {
            assert!(matches!(res.unwrap_err(), Error::WrongKey));
        }
    }
}

#[test]
fn classic_keys_and_armor_work() {
    let tmp = tempfile::tempdir().unwrap();
    let src = sample_tree(tmp.path());
    let pair = keys::generate(KeyKind::Classic).unwrap();
    let out = tmp.path().join("a.tar.zst.age");
    let mut o = LockOptions::new(vec![src], out.clone(), EncryptKey::Recipients(vec![pair.recipient]));
    o.compression = Compression::Zstd;
    o.armor = true;
    lock(&o, &()).unwrap();
    assert!(fs::read_to_string(&out).unwrap().starts_with("-----BEGIN AGE ENCRYPTED FILE-----"));
    let entries = list(&out, &DecryptKey::Identities(vec![pair.identity]), &()).unwrap();
    assert!(entries.iter().any(|e| e.path == "Family Photos/2026/random.bin" && e.size == 300_000));
}

#[test]
fn mixing_post_quantum_and_classic_is_refused() {
    let tmp = tempfile::tempdir().unwrap();
    let src = sample_tree(tmp.path());
    let pq = keys::generate(KeyKind::PostQuantum).unwrap().recipient;
    let classic = keys::generate(KeyKind::Classic).unwrap().recipient;
    let out = tmp.path().join("m.tar.age");
    let err = lock_with(vec![src], out.clone(), EncryptKey::Recipients(vec![pq, classic]), Compression::None).unwrap_err();
    assert!(matches!(err, Error::InvalidKey(_)));
    assert!(!out.exists());
}

#[test]
fn files_and_folders_in_any_combination() {
    let tmp = tempfile::tempdir().unwrap();
    let a = tmp.path().join("a");
    let b = tmp.path().join("b");
    for d in [&a, &b] {
        fs::create_dir_all(d.join("docs")).unwrap();
        fs::write(d.join("docs/x.txt"), d.to_string_lossy().as_bytes()).unwrap();
    }
    fs::write(tmp.path().join("single.txt"), b"one").unwrap();
    let inputs = vec![a.join("docs"), b.join("docs"), tmp.path().join("single.txt")];
    let pair = keys::generate(KeyKind::PostQuantum).unwrap();
    let out = tmp.path().join("mix.tar.gz.age");
    lock_with(inputs, out.clone(), EncryptKey::Recipients(vec![pair.recipient]), Compression::Gzip).unwrap();

    let dest = tmp.path().join("dest");
    fs::create_dir(&dest).unwrap();
    let mut o = UnlockOptions::new(out, dest.clone(), DecryptKey::Identities(vec![pair.identity]));
    o.into_subfolder = false;
    let r = unlock(&o, &()).unwrap();
    assert_eq!(names(&dest), ["docs", "docs (2)", "single.txt"]);
    assert_eq!(r.items.len(), 3);
    assert_eq!(fs::read(dest.join("docs (2)/x.txt")).unwrap(), b.to_string_lossy().as_bytes());
}

#[test]
fn never_overwrites() {
    let tmp = tempfile::tempdir().unwrap();
    let src = sample_tree(tmp.path());
    let out = tmp.path().join("o.tar.age");
    fs::write(&out, b"precious").unwrap();
    let err = lock_with(vec![src.clone()], out.clone(), EncryptKey::Passphrase(secret("p")), Compression::None).unwrap_err();
    assert!(matches!(err, Error::OutputExists(_)));
    assert_eq!(fs::read(&out).unwrap(), b"precious");

    // Unlocking twice into the same folder creates "o (2)".
    let out = tmp.path().join("n.tar.age");
    lock_with(vec![src], out.clone(), EncryptKey::Passphrase(secret("p")), Compression::None).unwrap();
    let dest = tmp.path().join("dest");
    fs::create_dir(&dest).unwrap();
    for _ in 0..2 {
        unlock(&UnlockOptions::new(out.clone(), dest.clone(), DecryptKey::Passphrase(secret("p"))), &()).unwrap();
    }
    assert_eq!(names(&dest), ["n", "n (2)"]);
}

#[test]
fn damaged_files_produce_nothing() {
    let tmp = tempfile::tempdir().unwrap();
    let src = sample_tree(tmp.path());
    let out = tmp.path().join("d.tar.gz.age");
    lock_with(vec![src], out.clone(), EncryptKey::Passphrase(secret("p")), Compression::Gzip).unwrap();
    let good = fs::read(&out).unwrap();

    let flipped = {
        let mut b = good.clone();
        let i = b.len() - 100; // inside the last chunk: only detected at the very end
        b[i] ^= 1;
        b
    };
    let truncated = good[..good.len() - 50].to_vec();
    for (name, bytes) in [("flipped", flipped), ("truncated", truncated)] {
        let bad = tmp.path().join(format!("{name}.tar.gz.age"));
        fs::write(&bad, bytes).unwrap();
        let dest = tmp.path().join(format!("dest-{name}"));
        fs::create_dir(&dest).unwrap();
        let err = unlock(&UnlockOptions::new(bad, dest.clone(), DecryptKey::Passphrase(secret("p"))), &()).unwrap_err();
        assert!(matches!(err, Error::Corrupt(_)), "{name}: {err:?}");
        assert!(names(&dest).is_empty(), "{name}: left {:?}", names(&dest));
    }
}

#[test]
fn not_encrypted_files_are_recognised() {
    let tmp = tempfile::tempdir().unwrap();
    let f = tmp.path().join("hello.txt");
    fs::write(&f, b"just text").unwrap();
    assert!(matches!(inspect(&f), Err(Error::NotEncrypted)));
    assert!(matches!(list(&f, &DecryptKey::Passphrase(secret("x")), &()), Err(Error::NotEncrypted)));
}

#[test]
fn wrong_kind_of_key_is_explained() {
    let tmp = tempfile::tempdir().unwrap();
    let src = sample_tree(tmp.path());
    let pair = keys::generate(KeyKind::PostQuantum).unwrap();
    let out = tmp.path().join("k.tar.age");
    lock_with(vec![src], out.clone(), EncryptKey::Recipients(vec![pair.recipient]), Compression::None).unwrap();
    assert!(matches!(list(&out, &DecryptKey::Passphrase(secret("x")), &()), Err(Error::InvalidInput(_))));
}

struct CancelAfter {
    seen: AtomicU64,
    after: u64,
}

impl Observer for CancelAfter {
    fn progress(&self, p: &Progress) {
        self.seen.store(p.done, Ordering::SeqCst);
    }
    fn is_cancelled(&self) -> bool {
        self.seen.load(Ordering::SeqCst) >= self.after
    }
}

#[test]
fn cancelling_leaves_nothing_behind() {
    let tmp = tempfile::tempdir().unwrap();
    let big = tmp.path().join("big");
    fs::create_dir(&big).unwrap();
    fs::write(big.join("data.bin"), pseudo_random(5 << 20, 3)).unwrap();
    let out = tmp.path().join("c.tar.age");
    let obs = CancelAfter { seen: AtomicU64::new(0), after: 1 << 20 };
    let mut o = LockOptions::new(vec![big.clone()], out.clone(), EncryptKey::Passphrase(secret("p")));
    o.compression = Compression::None;
    let err = lock(&o, &obs).unwrap_err();
    assert!(matches!(err, Error::Cancelled), "{err:?}");
    assert_eq!(names(tmp.path()), ["big"]);

    lock(&o, &()).unwrap();
    let dest = tmp.path().join("dest");
    fs::create_dir(&dest).unwrap();
    let obs = CancelAfter { seen: AtomicU64::new(0), after: 1 << 20 };
    let err = unlock(&UnlockOptions::new(out, dest.clone(), DecryptKey::Passphrase(secret("p"))), &obs).unwrap_err();
    assert!(matches!(err, Error::Cancelled), "{err:?}");
    assert!(names(&dest).is_empty());
}

#[test]
fn progress_reaches_total() {
    #[derive(Default)]
    struct Last(std::sync::Mutex<Option<Progress>>);
    impl Observer for Last {
        fn progress(&self, p: &Progress) {
            *self.0.lock().unwrap() = Some(p.clone());
        }
    }
    let tmp = tempfile::tempdir().unwrap();
    let src = sample_tree(tmp.path());
    let last = Last::default();
    let out = tmp.path().join("p.tar.age");
    lock(&LockOptions::new(vec![src], out, EncryptKey::Passphrase(secret("p"))), &last).unwrap();
    let p = last.0.lock().unwrap().clone().unwrap();
    assert_eq!(p.done, p.total);
    assert_eq!(p.total, 300_000 + 6 + 4 + "¡Feliz Navidad!".len() as u64);
}

#[test]
fn empty_selection_is_refused() {
    let tmp = tempfile::tempdir().unwrap();
    let err = lock_with(vec![], tmp.path().join("e.tar.age"), EncryptKey::Passphrase(secret("p")), Compression::None).unwrap_err();
    assert!(matches!(err, Error::InvalidInput(_)));
    let err = lock_with(vec![tmp.path().join("missing")], tmp.path().join("e.tar.age"), EncryptKey::Passphrase(secret("p")), Compression::None).unwrap_err();
    assert!(matches!(err, Error::Io { .. }));
}

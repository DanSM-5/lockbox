//! Unlocking archives built by someone else must never write outside the chosen folder.

mod common;

use std::fs;
use std::io::Write;
use std::path::Path;

use common::*;
use lockbox_core::*;

/// Encrypts raw tar bytes with a passphrase, as an attacker could.
fn encrypt_raw(tar: &[u8], out: &Path) {
    let enc = age::Encryptor::with_user_passphrase(secret("p"));
    let mut w = enc.wrap_output(fs::File::create(out).unwrap()).unwrap();
    w.write_all(tar).unwrap();
    w.finish().unwrap();
}

/// Writes a raw tar header + data, bypassing the `tar` crate's own path checks.
fn raw_entry(out: &mut Vec<u8>, path: &str, kind: u8, link: &str, data: &[u8]) {
    let mut h = [0u8; 512];
    h[..path.len()].copy_from_slice(path.as_bytes());
    h[100..107].copy_from_slice(b"0000644");
    h[108..115].copy_from_slice(b"0000000");
    h[116..123].copy_from_slice(b"0000000");
    h[124..135].copy_from_slice(format!("{:011o}", data.len()).as_bytes());
    h[136..147].copy_from_slice(b"00000000000");
    h[156] = kind;
    h[157..157 + link.len()].copy_from_slice(link.as_bytes());
    h[257..263].copy_from_slice(b"ustar\0");
    h[263..265].copy_from_slice(b"00");
    h[148..156].copy_from_slice(b"        ");
    let sum: u32 = h.iter().map(|&b| b as u32).sum();
    h[148..155].copy_from_slice(format!("{sum:06o}\0").as_bytes());
    out.extend_from_slice(&h);
    out.extend_from_slice(data);
    out.resize(out.len().div_ceil(512) * 512, 0);
}

fn unlock_raw(tar: Vec<u8>) -> (tempfile::TempDir, Result<UnlockSummary>) {
    let tmp = tempfile::tempdir().unwrap();
    let mut tar = tar;
    tar.extend_from_slice(&[0u8; 1024]);
    let file = tmp.path().join("evil.tar.age");
    encrypt_raw(&tar, &file);
    let dest = tmp.path().join("dest");
    fs::create_dir(&dest).unwrap();
    let r = unlock(&UnlockOptions::new(file, dest, DecryptKey::Passphrase(secret("p"))), &());
    (tmp, r)
}

#[test]
fn parent_and_absolute_paths_are_skipped() {
    let mut t = Vec::new();
    raw_entry(&mut t, "../escaped.txt", b'0', "", b"x");
    raw_entry(&mut t, "/tmp/lockbox-absolute-test.txt", b'0', "", b"x");
    raw_entry(&mut t, "ok/../../escaped2.txt", b'0', "", b"x");
    raw_entry(&mut t, "ok/fine.txt", b'0', "", b"fine");
    let (tmp, r) = unlock_raw(t);
    let r = r.unwrap();
    assert_eq!(r.report.warnings.len(), 3, "{:?}", r.report.warnings);
    assert!(r.report.warnings.iter().all(|w| matches!(w, Warning::UnsafePath { .. })));
    assert_eq!(r.report.warnings[0].path(), "../escaped.txt");
    assert!(!tmp.path().join("escaped.txt").exists());
    assert!(!tmp.path().join("escaped2.txt").exists());
    assert!(!Path::new("/tmp/lockbox-absolute-test.txt").exists());
    assert_eq!(fs::read(r.output.join("ok/fine.txt")).unwrap(), b"fine");
}

#[cfg(unix)]
#[test]
fn links_cannot_be_used_to_escape() {
    let mut t = Vec::new();
    // A link pointing outside, then a file written "through" it.
    raw_entry(&mut t, "outside", b'2', "../..", b"");
    raw_entry(&mut t, "outside/pwned.txt", b'0', "", b"x");
    raw_entry(&mut t, "abs", b'2', "/etc", b"");
    raw_entry(&mut t, "good-link", b'2', "target.txt", b"");
    raw_entry(&mut t, "target.txt", b'0', "", b"t");
    let (tmp, r) = unlock_raw(t);
    let r = r.unwrap();
    assert!(!tmp.path().join("pwned.txt").exists());
    // "outside/pwned.txt" became a real folder inside the output, not a write through a link.
    assert!(r.output.join("outside").symlink_metadata().unwrap().is_dir());
    assert!(r.output.join("abs").symlink_metadata().is_err());
    assert_eq!(fs::read_link(r.output.join("good-link")).unwrap(), Path::new("target.txt"));
    assert_eq!(r.report.warnings.len(), 2, "{:?}", r.report.warnings);
    assert_eq!(r.report.warnings.iter().map(Warning::kind).collect::<Vec<_>>(), ["linkOutside", "linkOutside"]);
}

#[test]
fn hard_links_and_devices_are_skipped() {
    let mut t = Vec::new();
    raw_entry(&mut t, "a.txt", b'0', "", b"a");
    raw_entry(&mut t, "hard", b'1', "/etc/passwd", b"");
    raw_entry(&mut t, "dev", b'3', "", b"");
    let (_tmp, r) = unlock_raw(t);
    let r = r.unwrap();
    assert_eq!(names(&r.output), ["a.txt"]);
    assert_eq!(r.report.warnings.len(), 2);
}

#[cfg(unix)]
#[test]
fn setuid_bits_are_dropped() {
    use std::os::unix::fs::PermissionsExt;
    let mut t = Vec::new();
    raw_entry(&mut t, "tool", b'0', "", b"#!/bin/sh\n");
    t[100..107].copy_from_slice(b"0004755");
    // recompute checksum
    t[148..156].copy_from_slice(b"        ");
    let sum: u32 = t[..512].iter().map(|&b| b as u32).sum();
    t[148..155].copy_from_slice(format!("{sum:06o}\0").as_bytes());
    let (_tmp, r) = unlock_raw(t);
    let mode = fs::metadata(r.unwrap().output.join("tool")).unwrap().permissions().mode();
    assert_eq!(mode & 0o7777, 0o755);
}

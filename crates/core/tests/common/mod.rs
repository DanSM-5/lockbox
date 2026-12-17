//! Helpers shared by the integration tests.
#![allow(dead_code)]

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use lockbox_core::SecretString;

pub fn secret(s: &str) -> SecretString {
    SecretString::from(s.to_owned())
}

/// Builds a varied tree: nested folders, an empty folder, an empty file, a binary file,
/// non-ASCII names and a path longer than 100 bytes (needs tar's long-name extension).
pub fn sample_tree(root: &Path) -> PathBuf {
    let top = root.join("Family Photos");
    let long = "a-very-long-folder-name-that-keeps-going-and-going".repeat(2);
    let files: Vec<(PathBuf, Vec<u8>)> = vec![
        ("notes.txt".into(), b"hello\n".to_vec()),
        ("empty.bin".into(), vec![]),
        ("2026/Navidad ñandú 🎄.txt".into(), "¡Feliz Navidad!".as_bytes().to_vec()),
        ("2026/random.bin".into(), pseudo_random(300_000, 7)),
        (PathBuf::from(&long).join("deep.txt"), b"deep".to_vec()),
    ];
    for (rel, data) in files {
        let p = top.join(rel);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, data).unwrap();
    }
    fs::create_dir_all(top.join("empty folder")).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink("notes.txt", top.join("link-to-notes")).unwrap();
    top
}

pub fn pseudo_random(len: usize, mut seed: u64) -> Vec<u8> {
    (0..len)
        .map(|_| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed as u8
        })
        .collect()
}

/// Relative path → file contents (`None` for folders, `Some("-> target")` for links).
pub fn snapshot(root: &Path) -> BTreeMap<String, Option<Vec<u8>>> {
    let mut out = BTreeMap::new();
    walk(root, root, &mut out);
    out
}

fn walk(root: &Path, dir: &Path, out: &mut BTreeMap<String, Option<Vec<u8>>>) {
    for e in fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        let rel = p.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/");
        let meta = fs::symlink_metadata(&p).unwrap();
        if meta.file_type().is_symlink() {
            let t = fs::read_link(&p).unwrap();
            out.insert(rel, Some(format!("-> {}", t.display()).into_bytes()));
        } else if meta.is_dir() {
            out.insert(rel, None);
            walk(root, &p, out);
        } else {
            out.insert(rel, Some(fs::read(&p).unwrap()));
        }
    }
}

/// Names of all entries directly in `dir`.
pub fn names(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> =
        fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    v.sort();
    v
}

pub fn which(cmd: &str) -> bool {
    std::process::Command::new(cmd)
        .arg("--version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

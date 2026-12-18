//! File names: what a locked file is called, and what folder it unlocks into.

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::compression::Compression;

/// Extensions Lockbox recognises after the base name, outermost last.
const KNOWN_LAYERS: [&str; 8] = ["age", "gpg", "asc", "gz", "xz", "zst", "bz2", "tar"];

/// `<base>.tar[.<comp>].<cipher>`, e.g. `Photos.tar.gz.age`.
pub fn locked_file_name(base: &str, compression: Compression, cipher_ext: &str) -> String {
    match compression.extension() {
        Some(c) => format!("{base}.tar.{c}.{cipher_ext}"),
        None => format!("{base}.tar.{cipher_ext}"),
    }
}

/// A sensible base name for the selected inputs: the item's own name when there is one item
/// (without its extension, for files), otherwise `Lockbox YYYY-MM-DD`.
pub fn suggest_base_name(inputs: &[PathBuf]) -> String {
    if let [single] = inputs {
        let name = if single.is_dir() { single.file_name() } else { single.file_stem() };
        if let Some(n) = name.map(|n| n.to_string_lossy().into_owned()).filter(|n| !n.is_empty()) {
            return n;
        }
    }
    format!("Lockbox {}", today())
}

/// Removes Lockbox's layer extensions: `Photos.tar.gz.age` → `Photos`.
pub fn strip_layers(file_name: &str) -> String {
    let mut s = file_name;
    while let Some((stem, ext)) = s.rsplit_once('.') {
        if stem.is_empty() || !KNOWN_LAYERS.contains(&ext.to_ascii_lowercase().as_str()) {
            break;
        }
        s = stem;
    }
    if let Some(stem) = s.strip_suffix(".tgz") { stem.into() } else { s.into() }
}

/// A path in `dir` named `name` that does not exist yet: `name`, `name (2)`, `name (3)`, ...
/// The counter goes before the extensions: `Photos (2).tar.gz.age`, `note (2).txt`.
pub fn unique_path(dir: &Path, name: &str) -> PathBuf {
    let mut base = strip_layers(name);
    if base == name
        && let Some((stem, _)) = name.rsplit_once('.').filter(|(stem, _)| !stem.is_empty())
    {
        base = stem.to_owned();
    }
    let suffix = &name[base.len()..];
    let mut candidate = dir.join(name);
    let mut n = 2;
    while candidate.symlink_metadata().is_ok() {
        candidate = dir.join(format!("{base} ({n}){suffix}"));
        n += 1;
    }
    candidate
}

/// Today's date (UTC) as `YYYY-MM-DD`, without pulling in a date library.
pub fn today() -> String {
    let days = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() / 86_400).unwrap_or(0);
    let (y, m, d) = civil_from_days(days as i64);
    format!("{y:04}-{m:02}-{d:02}")
}

/// Howard Hinnant's days-to-civil algorithm.
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        assert_eq!(locked_file_name("Photos", Compression::Gzip, "age"), "Photos.tar.gz.age");
        assert_eq!(locked_file_name("Photos", Compression::None, "age"), "Photos.tar.age");
        assert_eq!(locked_file_name("x", Compression::Zstd, "age"), "x.tar.zst.age");
    }

    #[test]
    fn strips_layers() {
        assert_eq!(strip_layers("Photos.tar.gz.age"), "Photos");
        assert_eq!(strip_layers("my.report.pdf.tar.xz.age"), "my.report.pdf");
        assert_eq!(strip_layers("backup.tgz.age"), "backup");
        assert_eq!(strip_layers("plain.txt"), "plain.txt");
        assert_eq!(strip_layers(".age"), ".age");
    }

    #[test]
    fn unique_paths() {
        let dir = tempfile::tempdir().unwrap();
        let p = unique_path(dir.path(), "a.tar.gz.age");
        assert_eq!(p, dir.path().join("a.tar.gz.age"));
        std::fs::write(&p, b"").unwrap();
        assert_eq!(unique_path(dir.path(), "a.tar.gz.age"), dir.path().join("a (2).tar.gz.age"));
        std::fs::create_dir(dir.path().join("Photos")).unwrap();
        assert_eq!(unique_path(dir.path(), "Photos"), dir.path().join("Photos (2)"));
        std::fs::write(dir.path().join("note.txt"), b"").unwrap();
        assert_eq!(unique_path(dir.path(), "note.txt"), dir.path().join("note (2).txt"));
        std::fs::write(dir.path().join(".bashrc"), b"").unwrap();
        assert_eq!(unique_path(dir.path(), ".bashrc"), dir.path().join(".bashrc (2)"));
    }

    #[test]
    fn suggests_names() {
        let dir = tempfile::tempdir().unwrap();
        let f = dir.path().join("tax-return.pdf");
        std::fs::write(&f, b"").unwrap();
        assert_eq!(suggest_base_name(std::slice::from_ref(&f)), "tax-return");
        assert_eq!(suggest_base_name(&[dir.path().to_path_buf()]), dir.path().file_name().unwrap().to_string_lossy());
        assert!(suggest_base_name(&[f.clone(), f]).starts_with("Lockbox 20"));
    }

    #[test]
    fn civil_dates() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(20_819), (2027, 1, 1));
        assert_eq!(civil_from_days(11_016), (2000, 2, 29));
    }
}

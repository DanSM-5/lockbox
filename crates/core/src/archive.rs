//! Tar packing (walk inputs, write entries) and safe unpacking (DESIGN.md §6).

use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Component, Path, PathBuf};

use crate::progress::{Tracker, TrackedReader};
use crate::{Error, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryKind {
    File,
    Dir,
    Symlink,
    Other,
}

/// One item to put in, or found in, an archive.
#[derive(Debug, Clone)]
pub struct EntryInfo {
    /// Path inside the archive, `/`-separated.
    pub path: String,
    pub kind: EntryKind,
    pub size: u64,
}

/// A planned archive entry: where it comes from on disk and its name inside the archive.
#[derive(Debug)]
pub(crate) struct Planned {
    pub source: PathBuf,
    pub info: EntryInfo,
}

/// Walks the inputs and lists everything to archive. Each input becomes a top-level entry
/// named after its file name; clashing names get " (2)", " (3)", ... Symlinks are stored as
/// links, never followed.
pub(crate) fn plan(inputs: &[PathBuf]) -> Result<Vec<Planned>> {
    if inputs.is_empty() {
        return Err(Error::InvalidInput("nothing selected".into()));
    }
    let mut out = Vec::new();
    let mut top_names = HashSet::new();
    for input in inputs {
        let meta = fs::symlink_metadata(input).map_err(|e| Error::io(input, e))?;
        let base = input
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .filter(|n| !n.is_empty())
            .ok_or_else(|| Error::InvalidInput(format!("can't lock {}", input.display())))?;
        let name = unique_name(&base, &mut top_names);
        walk(input, &meta, name, &mut out)?;
    }
    Ok(out)
}

fn unique_name(base: &str, taken: &mut HashSet<String>) -> String {
    let mut name = base.to_owned();
    let mut n = 2;
    while !taken.insert(name.to_lowercase()) {
        name = format!("{base} ({n})");
        n += 1;
    }
    name
}

fn walk(path: &Path, meta: &fs::Metadata, name: String, out: &mut Vec<Planned>) -> Result<()> {
    let ft = meta.file_type();
    if ft.is_symlink() {
        out.push(Planned { source: path.into(), info: EntryInfo { path: name, kind: EntryKind::Symlink, size: 0 } });
    } else if ft.is_dir() {
        out.push(Planned { source: path.into(), info: EntryInfo { path: name.clone(), kind: EntryKind::Dir, size: 0 } });
        let mut children = fs::read_dir(path)
            .map_err(|e| Error::io(path, e))?
            .collect::<io::Result<Vec<_>>>()
            .map_err(|e| Error::io(path, e))?;
        children.sort_by_key(|c| c.file_name());
        for child in children {
            let child_path = child.path();
            let child_meta = fs::symlink_metadata(&child_path).map_err(|e| Error::io(&child_path, e))?;
            let child_name = format!("{name}/{}", child.file_name().to_string_lossy());
            walk(&child_path, &child_meta, child_name, out)?;
        }
    } else if ft.is_file() {
        out.push(Planned {
            source: path.into(),
            info: EntryInfo { path: name, kind: EntryKind::File, size: meta.len() },
        });
    }
    // Sockets, FIFOs and devices are skipped: they can't be meaningfully restored.
    Ok(())
}

/// Writes the planned entries as a tar stream into `out`, then returns `out`.
pub(crate) fn write<W: Write>(planned: &[Planned], out: W, tracker: &Tracker) -> Result<W> {
    let mut builder = tar::Builder::new(out);
    for p in planned {
        tracker.check_cancel()?;
        tracker.set_current(&p.info.path);
        let meta = fs::symlink_metadata(&p.source).map_err(|e| Error::io(&p.source, e))?;
        let mut header = tar::Header::new_gnu();
        header.set_metadata_in_mode(&meta, tar::HeaderMode::Complete);
        match p.info.kind {
            EntryKind::Dir => {
                header.set_size(0);
                builder.append_data(&mut header, format!("{}/", p.info.path), io::empty())?;
            }
            EntryKind::Symlink => {
                let target = fs::read_link(&p.source).map_err(|e| Error::io(&p.source, e))?;
                header.set_size(0);
                builder.append_link(&mut header, &p.info.path, target)?;
            }
            EntryKind::File => {
                let file = File::open(&p.source).map_err(|e| Error::io(&p.source, e))?;
                let size = meta.len();
                header.set_size(size);
                let reader = ExactReader { inner: file.take(size), left: size, path: &p.source };
                builder
                    .append_data(&mut header, &p.info.path, TrackedReader::new(reader, tracker))
                    .map_err(|e| with_path(e, &p.source))?;
            }
            EntryKind::Other => {}
        }
    }
    Ok(builder.into_inner()?)
}

fn with_path(e: io::Error, path: &Path) -> Error {
    if crate::progress::is_cancel(&e) { Error::Cancelled } else { Error::io(path, e) }
}

/// Reads exactly `left` bytes; fails if the file shrank while being read (a header with the
/// wrong size would corrupt the archive).
struct ExactReader<'p, R> {
    inner: R,
    left: u64,
    path: &'p Path,
}

impl<R: Read> Read for ExactReader<'_, R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.inner.read(buf)?;
        if n == 0 && self.left > 0 && !buf.is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                format!("{} changed while it was being locked", self.path.display()),
            ));
        }
        self.left -= n as u64;
        Ok(n)
    }
}

/// An archive entry that was skipped or changed while unpacking. Structured, so frontends can
/// describe it in the user's language; `Display` gives English.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Warning {
    /// Absolute path or `..`: refused.
    UnsafePath { path: String },
    /// A name not allowed on this system was adjusted.
    Renamed { path: String, to: String },
    /// A link pointing outside the folder: refused.
    LinkOutside { path: String },
    /// Links can't be created on this system (Windows).
    LinkUnsupported { path: String },
    /// Hard links, devices, FIFOs and other special entries.
    Unsupported { path: String },
}

impl Warning {
    /// The archive path concerned.
    pub fn path(&self) -> &str {
        match self {
            Warning::UnsafePath { path }
            | Warning::Renamed { path, .. }
            | Warning::LinkOutside { path }
            | Warning::LinkUnsupported { path }
            | Warning::Unsupported { path } => path,
        }
    }

    /// A stable identifier for the kind of warning.
    pub fn kind(&self) -> &'static str {
        match self {
            Warning::UnsafePath { .. } => "unsafePath",
            Warning::Renamed { .. } => "renamed",
            Warning::LinkOutside { .. } => "linkOutside",
            Warning::LinkUnsupported { .. } => "linkUnsupported",
            Warning::Unsupported { .. } => "unsupported",
        }
    }
}

impl std::fmt::Display for Warning {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Warning::UnsafePath { path } => write!(f, "skipped unsafe path: {path}"),
            Warning::Renamed { path, to } => write!(f, "renamed {path} to {to}"),
            Warning::LinkOutside { path } => write!(f, "skipped link {path}: it points outside the folder"),
            Warning::LinkUnsupported { path } => write!(f, "skipped link {path}: links are not supported here"),
            Warning::Unsupported { path } => write!(f, "skipped {path}: unsupported entry type"),
        }
    }
}

/// What happened during unpacking that the user should know about.
#[derive(Debug, Default)]
pub struct UnpackReport {
    pub files: u64,
    pub dirs: u64,
    pub bytes: u64,
    /// Entries skipped or renamed.
    pub warnings: Vec<Warning>,
}

/// Unpacks a tar stream into `root`, which must be an empty directory created for this purpose.
///
/// Every path is checked: absolute paths, `..`, and symlinks pointing outside `root` are
/// refused. Names that are invalid on Windows are adjusted when `windows_names` is set.
/// Symlinks are created last, so no file is ever written through one.
pub(crate) fn unpack<R: Read>(input: R, root: &Path, windows_names: bool, tracker: &Tracker) -> Result<UnpackReport> {
    let mut archive = tar::Archive::new(input);
    let mut report = UnpackReport::default();
    let mut links: Vec<(PathBuf, PathBuf)> = Vec::new();
    for entry in archive.entries().map_err(corrupt)? {
        tracker.check_cancel()?;
        let mut entry = entry.map_err(corrupt)?;
        let raw = entry.path_bytes().into_owned();
        let display = String::from_utf8_lossy(&raw).into_owned();
        let Some((rel, renamed)) = safe_relative(&display, windows_names) else {
            report.warnings.push(Warning::UnsafePath { path: display });
            continue;
        };
        if rel.as_os_str().is_empty() {
            continue;
        }
        if renamed {
            report.warnings.push(Warning::Renamed { path: display.clone(), to: rel.display().to_string() });
        }
        tracker.set_current(&display);
        let dest = root.join(&rel);
        let header = entry.header();
        let mode = header.mode().unwrap_or(0o644);
        let mtime = header.mtime().ok();
        match header.entry_type() {
            tar::EntryType::Directory => {
                fs::create_dir_all(&dest).map_err(|e| Error::io(&dest, e))?;
                report.dirs += 1;
            }
            tar::EntryType::Regular | tar::EntryType::Continuous => {
                if let Some(parent) = dest.parent() {
                    fs::create_dir_all(parent).map_err(|e| Error::io(parent, e))?;
                }
                let mut f = File::create(&dest).map_err(|e| Error::io(&dest, e))?;
                let n = io::copy(&mut entry, &mut f).map_err(corrupt)?;
                set_file_meta(&f, mode, mtime);
                report.files += 1;
                report.bytes += n;
            }
            tar::EntryType::Symlink => {
                let target = entry
                    .link_name_bytes()
                    .map(|b| PathBuf::from(String::from_utf8_lossy(&b).into_owned()))
                    .unwrap_or_default();
                if cfg!(windows) {
                    report.warnings.push(Warning::LinkUnsupported { path: display });
                } else if link_stays_inside(&rel, &target) {
                    links.push((dest, target));
                } else {
                    report.warnings.push(Warning::LinkOutside { path: display });
                }
            }
            tar::EntryType::XGlobalHeader | tar::EntryType::XHeader | tar::EntryType::GNULongName | tar::EntryType::GNULongLink => {}
            _ => {
                report.warnings.push(Warning::Unsupported { path: display });
            }
        }
    }
    for (dest, target) in links {
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent).map_err(|e| Error::io(parent, e))?;
        }
        make_symlink(&target, &dest).map_err(|e| Error::io(&dest, e))?;
    }
    Ok(report)
}

/// Lists a tar stream without writing anything.
pub(crate) fn list<R: Read>(input: R, tracker: &Tracker) -> Result<Vec<EntryInfo>> {
    let mut archive = tar::Archive::new(input);
    let mut out = Vec::new();
    for entry in archive.entries().map_err(corrupt)? {
        tracker.check_cancel()?;
        let mut entry = entry.map_err(corrupt)?;
        let path = String::from_utf8_lossy(&entry.path_bytes()).trim_end_matches('/').to_owned();
        tracker.set_current(&path);
        let kind = match entry.header().entry_type() {
            tar::EntryType::Directory => EntryKind::Dir,
            tar::EntryType::Regular | tar::EntryType::Continuous => EntryKind::File,
            tar::EntryType::Symlink => EntryKind::Symlink,
            _ => EntryKind::Other,
        };
        let size = entry.size();
        // Reading the data verifies it (decryption and checksums happen as it streams).
        io::copy(&mut entry, &mut io::sink()).map_err(corrupt)?;
        out.push(EntryInfo { path, kind, size });
    }
    Ok(out)
}

pub(crate) fn corrupt(e: io::Error) -> Error {
    if crate::progress::is_cancel(&e) {
        Error::Cancelled
    } else if e.kind() == io::ErrorKind::UnexpectedEof {
        Error::Corrupt("the file is truncated".into())
    } else if e.kind() == io::ErrorKind::InvalidData || e.kind() == io::ErrorKind::Other {
        Error::Corrupt(e.to_string())
    } else {
        e.into()
    }
}

/// Turns an archive path into a safe relative path. Returns `None` if the path must be refused,
/// and whether any component had to be renamed.
pub(crate) fn safe_relative(path: &str, windows_names: bool) -> Option<(PathBuf, bool)> {
    let path = path.replace('\\', "/");
    if path.starts_with('/') || has_drive_prefix(&path) {
        return None;
    }
    let mut out = PathBuf::new();
    let mut renamed = false;
    for part in path.split('/') {
        match part {
            "" | "." => continue,
            ".." => return None,
            name => {
                let fixed = if windows_names { windows_safe(name) } else { name.to_owned() };
                renamed |= fixed != name;
                out.push(fixed);
            }
        }
    }
    Some((out, renamed))
}

fn has_drive_prefix(p: &str) -> bool {
    let b = p.as_bytes();
    b.len() >= 2 && b[0].is_ascii_alphabetic() && b[1] == b':'
}

const WINDOWS_RESERVED: [&str; 22] = [
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8", "COM9",
    "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

/// Makes one file-name component valid on Windows.
pub(crate) fn windows_safe(name: &str) -> String {
    let mut s: String = name
        .chars()
        .map(|c| if c < ' ' || "<>:\"|?*".contains(c) { '_' } else { c })
        .collect();
    while s.ends_with('.') || s.ends_with(' ') {
        s.pop();
        s.push('_');
        if s.chars().all(|c| c == '_') {
            break;
        }
    }
    let stem = s.split('.').next().unwrap_or("").to_ascii_uppercase();
    if WINDOWS_RESERVED.contains(&stem.as_str()) {
        s.insert(0, '_');
    }
    s
}

/// True if a link at `link` (relative to the extraction root) pointing to `target` resolves to a
/// path inside the root.
pub(crate) fn link_stays_inside(link: &Path, target: &Path) -> bool {
    if target.is_absolute() || target.has_root() {
        return false;
    }
    let mut depth: i64 = link.components().count() as i64 - 1; // the link's parent folder
    for c in target.components() {
        match c {
            Component::Normal(_) => depth += 1,
            Component::ParentDir => {
                depth -= 1;
                if depth < 0 {
                    return false;
                }
            }
            Component::CurDir => {}
            Component::RootDir | Component::Prefix(_) => return false,
        }
    }
    true
}

#[cfg(unix)]
fn set_file_meta(f: &File, mode: u32, mtime: Option<u64>) {
    use std::os::unix::fs::PermissionsExt;
    let _ = f.set_permissions(fs::Permissions::from_mode(mode & 0o777)); // never setuid/setgid
    set_mtime(f, mtime);
}

#[cfg(not(unix))]
fn set_file_meta(f: &File, _mode: u32, mtime: Option<u64>) {
    set_mtime(f, mtime);
}

fn set_mtime(f: &File, mtime: Option<u64>) {
    if let Some(t) = mtime {
        let _ = f.set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(t));
    }
}

#[cfg(unix)]
fn make_symlink(target: &Path, link: &Path) -> io::Result<()> {
    std::os::unix::fs::symlink(target, link)
}

#[cfg(not(unix))]
fn make_symlink(_target: &Path, _link: &Path) -> io::Result<()> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuses_escaping_paths() {
        assert!(safe_relative("/etc/passwd", false).is_none());
        assert!(safe_relative("../x", false).is_none());
        assert!(safe_relative("a/../../x", false).is_none());
        assert!(safe_relative("a\\..\\..\\x", false).is_none());
        assert!(safe_relative("C:/Windows/x", false).is_none());
        assert_eq!(safe_relative("./a//b/", false).unwrap(), (PathBuf::from("a/b"), false));
    }

    #[test]
    fn fixes_windows_names() {
        assert_eq!(windows_safe("CON"), "_CON");
        assert_eq!(windows_safe("nul.txt"), "_nul.txt");
        assert_eq!(windows_safe("a:b?c"), "a_b_c");
        assert_eq!(windows_safe("trailing. "), "trailing._");
        assert_eq!(windows_safe("console.txt"), "console.txt");
        let (p, renamed) = safe_relative("dir/aux/x.txt", true).unwrap();
        assert!(renamed);
        assert_eq!(p, PathBuf::from("dir/_aux/x.txt"));
    }

    #[test]
    fn link_containment() {
        assert!(link_stays_inside(Path::new("a/link"), Path::new("file")));
        assert!(link_stays_inside(Path::new("a/b/link"), Path::new("../file")));
        assert!(!link_stays_inside(Path::new("a/link"), Path::new("../../file")));
        assert!(!link_stays_inside(Path::new("link"), Path::new("/etc/passwd")));
    }

    #[test]
    fn unique_top_level_names() {
        let mut taken = HashSet::new();
        assert_eq!(unique_name("Photos", &mut taken), "Photos");
        assert_eq!(unique_name("photos", &mut taken), "photos (2)");
        assert_eq!(unique_name("Photos", &mut taken), "Photos (3)");
    }
}

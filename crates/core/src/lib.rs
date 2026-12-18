//! Lockbox core: put files and folders into one encrypted file, and get them back.
//!
//! Locking is `tar → compress → encrypt`, streamed end to end. The result is named so the
//! standard tools can undo it, e.g. `age -d -i key.txt Photos.tar.gz.age | tar -xzf -`.
//!
//! ```no_run
//! use lockbox_core::{lock, unlock, LockOptions, UnlockOptions, EncryptKey, DecryptKey, Compression};
//! # fn main() -> lockbox_core::Result<()> {
//! let pair = lockbox_core::keys::generate(lockbox_core::keys::KeyKind::PostQuantum)?;
//! let out = lock(&LockOptions::new(
//!     vec!["Photos".into()],
//!     "Photos.tar.gz.age".into(),
//!     EncryptKey::Recipients(vec![pair.recipient.clone()]),
//! ), &())?;
//! unlock(&UnlockOptions::new(out.output, "restored".into(), DecryptKey::Identities(vec![pair.identity])), &())?;
//! # Ok(()) }
//! ```

mod archive;
pub mod cipher;
mod compression;
mod error;
pub mod keys;
pub mod naming;
mod progress;
pub mod share;
mod stream;

use std::fs::{self, File};
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};

pub use age::secrecy::{self, ExposeSecret, SecretString};
pub use archive::{EntryInfo, EntryKind, UnpackReport, Warning};
pub use cipher::{DecryptKey, EncryptKey, KeyRequirement, Protocol};
pub use compression::Compression;
pub use error::{Error, ErrorCode, Result};
pub use progress::{Observer, Progress};
pub use stream::{AtomicFile, FinishWrite};

use progress::{Tracker, TrackedReader};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// How to lock files.
pub struct LockOptions {
    /// Files and folders, in any combination.
    pub inputs: Vec<PathBuf>,
    /// The file to create, e.g. `…/Photos.tar.gz.age` (see [`naming::locked_file_name`]).
    pub output: PathBuf,
    pub key: EncryptKey,
    pub protocol: Protocol,
    pub compression: Compression,
    /// `None` uses the compression's default level.
    pub level: Option<u32>,
    /// ASCII-armored output (text instead of binary).
    pub armor: bool,
    pub overwrite: bool,
}

impl LockOptions {
    /// Options with the defaults: age, gzip, binary output, no overwrite.
    pub fn new(inputs: Vec<PathBuf>, output: PathBuf, key: EncryptKey) -> Self {
        LockOptions {
            inputs,
            output,
            key,
            protocol: Protocol::Age,
            compression: Compression::Gzip,
            level: None,
            armor: false,
            overwrite: false,
        }
    }
}

#[derive(Debug)]
pub struct LockSummary {
    pub output: PathBuf,
    pub files: u64,
    pub bytes_in: u64,
    pub bytes_out: u64,
}

/// Locks `inputs` into one encrypted file.
///
/// The output appears only when everything succeeded; on error or cancellation nothing is
/// left behind.
pub fn lock(opts: &LockOptions, observer: &dyn Observer) -> Result<LockSummary> {
    if let EncryptKey::Recipients(r) = &opts.key {
        keys::check_compatible(r)?;
    }
    let planned = archive::plan(&opts.inputs)?;
    let total: u64 = planned.iter().map(|p| p.info.size).sum();
    let files = planned.iter().filter(|p| p.info.kind == EntryKind::File).count() as u64;
    let tracker = Tracker::new(observer, total);

    let file = AtomicFile::create(&opts.output, opts.overwrite).map_err(|e| match e.kind() {
        std::io::ErrorKind::AlreadyExists => Error::OutputExists(opts.output.clone()),
        _ => Error::io(&opts.output, e),
    })?;
    let cipher = cipher::cipher_for(opts.protocol);
    let encrypted = cipher.encrypt(&opts.key, opts.armor, Box::new(file))?;
    let compressed = opts.compression.compressor(opts.level, encrypted)?;
    let compressed = archive::write(&planned, compressed, &tracker)?;
    compressed.finish().map_err(|e| match e.kind() {
        std::io::ErrorKind::AlreadyExists => Error::OutputExists(opts.output.clone()),
        _ => Error::io(&opts.output, e),
    })?;
    tracker.finish();

    let bytes_out = fs::metadata(&opts.output).map(|m| m.len()).unwrap_or(0);
    Ok(LockSummary { output: opts.output.clone(), files, bytes_in: total, bytes_out })
}

/// How to unlock a file.
pub struct UnlockOptions {
    pub input: PathBuf,
    /// Folder to unlock into. It must exist.
    pub dest_dir: PathBuf,
    pub key: DecryptKey,
    /// Put everything in a new folder named after the file (`Photos.tar.gz.age` → `Photos/`),
    /// instead of directly in `dest_dir`.
    pub into_subfolder: bool,
}

impl UnlockOptions {
    pub fn new(input: PathBuf, dest_dir: PathBuf, key: DecryptKey) -> Self {
        UnlockOptions { input, dest_dir, key, into_subfolder: true }
    }
}

#[derive(Debug)]
pub struct UnlockSummary {
    /// The new folder (with `into_subfolder`), or `dest_dir`.
    pub output: PathBuf,
    /// Top-level items created.
    pub items: Vec<PathBuf>,
    pub report: UnpackReport,
}

/// Unlocks a file into a folder.
///
/// Everything is first unpacked into a hidden staging folder inside `dest_dir` and only moved
/// into place once the whole file has been read and verified, so a damaged or tampered file
/// produces nothing. Existing files are never overwritten: clashing names get " (2)".
pub fn unlock(opts: &UnlockOptions, observer: &dyn Observer) -> Result<UnlockSummary> {
    if !opts.dest_dir.is_dir() {
        return Err(Error::InvalidInput(format!("{} is not a folder", opts.dest_dir.display())));
    }
    let total = fs::metadata(&opts.input).map_err(|e| Error::io(&opts.input, e))?.len();
    let tracker = Tracker::new(observer, total);
    let staging = tempfile::Builder::new()
        .prefix(".lockbox-")
        .tempdir_in(&opts.dest_dir)
        .map_err(|e| Error::io(&opts.dest_dir, e))?;

    let report = {
        let mut plain = open_plaintext(&opts.input, &opts.key, &tracker)?;
        let report = archive::unpack(&mut plain, staging.path(), cfg!(windows), &tracker)?;
        // Read to the very end: the final chunk's authentication and the compressor's
        // checksum are only verified there.
        std::io::copy(&mut plain, &mut std::io::sink()).map_err(archive::corrupt)?;
        report
    };
    tracker.check_cancel().map_err(archive::corrupt)?;

    let file_name = opts.input.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let mut items = Vec::new();
    let output = if opts.into_subfolder {
        let mut name = naming::strip_layers(&file_name);
        if name.is_empty() || name == file_name {
            name = format!("{file_name} (unlocked)");
        }
        let target = naming::unique_path(&opts.dest_dir, &name);
        let staged = staging.keep();
        fs::rename(&staged, &target).map_err(|e| Error::io(&target, e))?;
        items.push(target.clone());
        target
    } else {
        for child in fs::read_dir(staging.path()).map_err(|e| Error::io(staging.path(), e))? {
            let child = child.map_err(|e| Error::io(staging.path(), e))?;
            let target = naming::unique_path(&opts.dest_dir, &child.file_name().to_string_lossy());
            fs::rename(child.path(), &target).map_err(|e| Error::io(&target, e))?;
            items.push(target);
        }
        opts.dest_dir.clone()
    };
    tracker.finish();
    Ok(UnlockSummary { output, items, report })
}

/// Lists what a locked file contains, without unpacking. The whole file is read and verified.
pub fn list(input: &Path, key: &DecryptKey, observer: &dyn Observer) -> Result<Vec<EntryInfo>> {
    let total = fs::metadata(input).map_err(|e| Error::io(input, e))?.len();
    let tracker = Tracker::new(observer, total);
    let mut plain = open_plaintext(input, key, &tracker)?;
    let entries = archive::list(&mut plain, &tracker)?;
    std::io::copy(&mut plain, &mut std::io::sink()).map_err(archive::corrupt)?;
    tracker.check_cancel().map_err(archive::corrupt)?;
    tracker.finish();
    Ok(entries)
}

/// What [`inspect`] finds out about a file without any key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Inspection {
    pub protocol: Protocol,
    pub requirement: KeyRequirement,
    pub size: u64,
}

/// Tells whether a file is a locked file, and whether it needs a key or a passphrase.
pub fn inspect(input: &Path) -> Result<Inspection> {
    let size = fs::metadata(input).map_err(|e| Error::io(input, e))?.len();
    let mut reader = BufReader::new(File::open(input).map_err(|e| Error::io(input, e))?);
    let cipher = detect_cipher(&mut reader, input)?;
    let requirement = cipher.requirement(Box::new(reader))?;
    Ok(Inspection { protocol: cipher.protocol(), requirement, size })
}

fn detect_cipher(reader: &mut impl BufRead, path: &Path) -> Result<&'static dyn cipher::Cipher> {
    let header = reader.fill_buf().map_err(|e| Error::io(path, e))?;
    cipher::detect(header).ok_or(Error::NotEncrypted)
}

/// Opens `input` and returns a reader of the decrypted, decompressed tar stream.
fn open_plaintext<'t>(input: &Path, key: &DecryptKey, tracker: &'t Tracker<'t>) -> Result<Box<dyn Read + 't>> {
    let file = File::open(input).map_err(|e| Error::io(input, e))?;
    let mut reader = BufReader::with_capacity(256 * 1024, TrackedReader::new(file, tracker));
    let cipher = detect_cipher(&mut reader, input)?;
    let decrypted = cipher.decrypt(key, Box::new(reader))?;
    let mut decrypted = BufReader::with_capacity(256 * 1024, decrypted);
    let head = decrypted.fill_buf().map_err(archive::corrupt)?;
    let compression = Compression::sniff(head);
    Ok(compression.decompressor(Box::new(decrypted))?)
}

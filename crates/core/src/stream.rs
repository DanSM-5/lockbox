//! Writers that must be explicitly finished, so that every layer of the pipeline
//! (tar → compressor → encryptor → file) can flush its trailer in the right order.

use std::fs::{self, File};
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};

/// A writer that needs a final step (trailer, checksum, rename) once all data is written.
/// `finish` finishes this layer and then the layer underneath it.
pub trait FinishWrite: Write {
    fn finish(self: Box<Self>) -> io::Result<()>;
}

/// Writes to `<target>.part`, and renames it to `<target>` only when finished.
/// Dropping it unfinished (error, cancel, panic) deletes the partial file.
pub struct AtomicFile {
    out: Option<BufWriter<File>>,
    part: PathBuf,
    target: PathBuf,
    overwrite: bool,
}

impl AtomicFile {
    pub fn create(target: &Path, overwrite: bool) -> io::Result<Self> {
        if !overwrite && target.exists() {
            return Err(io::Error::new(io::ErrorKind::AlreadyExists, "output already exists"));
        }
        let mut part = target.as_os_str().to_owned();
        part.push(".part");
        let part = PathBuf::from(part);
        let file = File::options().write(true).create(true).truncate(true).open(&part)?;
        Ok(AtomicFile {
            out: Some(BufWriter::with_capacity(256 * 1024, file)),
            part,
            target: target.to_owned(),
            overwrite,
        })
    }

    fn out(&mut self) -> &mut BufWriter<File> {
        self.out.as_mut().expect("AtomicFile used after finish")
    }
}

impl Write for AtomicFile {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.out().write(buf)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.out().flush()
    }
}

impl FinishWrite for AtomicFile {
    fn finish(mut self: Box<Self>) -> io::Result<()> {
        let out = self.out.take().expect("finished twice");
        let file = out.into_inner().map_err(|e| e.into_error())?;
        file.sync_all()?;
        drop(file);
        if !self.overwrite && self.target.exists() {
            return Err(io::Error::new(io::ErrorKind::AlreadyExists, "output already exists"));
        }
        fs::rename(&self.part, &self.target)?;
        self.part = PathBuf::new(); // renamed: nothing to clean up
        Ok(())
    }
}

impl Drop for AtomicFile {
    fn drop(&mut self) {
        if !self.part.as_os_str().is_empty() {
            self.out = None;
            let _ = fs::remove_file(&self.part);
        }
    }
}

/// A finishable writer that hands its bytes to a shared buffer, so tests can get them back.
#[cfg(test)]
pub(crate) struct SharedBuf(pub(crate) std::rc::Rc<std::cell::RefCell<Vec<u8>>>);

#[cfg(test)]
impl Write for SharedBuf {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.borrow_mut().extend_from_slice(buf);
        Ok(buf.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[cfg(test)]
impl FinishWrite for SharedBuf {
    fn finish(self: Box<Self>) -> io::Result<()> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renames_only_on_finish() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("out.bin");
        let mut f = Box::new(AtomicFile::create(&target, false).unwrap());
        f.write_all(b"hello").unwrap();
        assert!(!target.exists());
        assert!(dir.path().join("out.bin.part").exists());
        f.finish().unwrap();
        assert_eq!(fs::read(&target).unwrap(), b"hello");
        assert!(!dir.path().join("out.bin.part").exists());
    }

    #[test]
    fn drop_removes_partial_file() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("out.bin");
        {
            let mut f = AtomicFile::create(&target, false).unwrap();
            f.write_all(b"partial").unwrap();
        }
        assert!(fs::read_dir(dir.path()).unwrap().next().is_none());
    }

    #[test]
    fn refuses_to_overwrite() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("out.bin");
        fs::write(&target, b"keep").unwrap();
        let err = AtomicFile::create(&target, false).err().unwrap();
        assert_eq!(err.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(fs::read(&target).unwrap(), b"keep");
    }
}

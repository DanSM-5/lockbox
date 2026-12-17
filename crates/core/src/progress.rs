//! Progress reporting and cancellation.

use std::cell::{Cell, RefCell};
use std::io::{self, Read};

/// A snapshot of how far a job has got.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Progress {
    /// Bytes processed so far (input file bytes when locking, encrypted bytes when unlocking).
    pub done: u64,
    /// Total bytes expected.
    pub total: u64,
    /// The archive path being processed, if any.
    pub current: String,
}

/// Receives progress and is asked, frequently, whether to stop.
///
/// Both methods have no-op defaults, so `&()` can be passed when nothing is needed.
pub trait Observer {
    fn progress(&self, _progress: &Progress) {}
    fn is_cancelled(&self) -> bool {
        false
    }
}

impl Observer for () {}

/// Emit at most one progress event per this many bytes.
const EMIT_EVERY: u64 = 1 << 20;

/// Counts bytes for one job and forwards throttled updates to an [`Observer`].
pub(crate) struct Tracker<'a> {
    observer: &'a dyn Observer,
    done: Cell<u64>,
    total: u64,
    last_emit: Cell<u64>,
    current: RefCell<String>,
}

/// Marker carried inside an `io::Error` when the observer cancels mid-stream.
#[derive(Debug)]
pub(crate) struct CancelledMarker;

impl std::fmt::Display for CancelledMarker {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("cancelled")
    }
}

impl std::error::Error for CancelledMarker {}

impl<'a> Tracker<'a> {
    pub(crate) fn new(observer: &'a dyn Observer, total: u64) -> Self {
        Tracker {
            observer,
            done: Cell::new(0),
            total,
            last_emit: Cell::new(0),
            current: RefCell::new(String::new()),
        }
    }

    pub(crate) fn check_cancel(&self) -> io::Result<()> {
        if self.observer.is_cancelled() {
            Err(io::Error::other(CancelledMarker))
        } else {
            Ok(())
        }
    }

    pub(crate) fn set_current(&self, name: &str) {
        name.clone_into(&mut self.current.borrow_mut());
        self.emit();
    }

    pub(crate) fn add(&self, n: u64) {
        let done = self.done.get() + n;
        self.done.set(done);
        if done - self.last_emit.get() >= EMIT_EVERY {
            self.emit();
        }
    }

    pub(crate) fn emit(&self) {
        let done = self.done.get();
        self.last_emit.set(done);
        self.observer.progress(&Progress {
            done,
            total: self.total,
            current: self.current.borrow().clone(),
        });
    }

    pub(crate) fn finish(&self) {
        self.done.set(self.total.max(self.done.get()));
        self.emit();
    }
}

/// A reader that reports every byte it reads and stops when cancelled.
pub(crate) struct TrackedReader<'t, 'a, R> {
    inner: R,
    tracker: &'t Tracker<'a>,
}

impl<'t, 'a, R> TrackedReader<'t, 'a, R> {
    pub(crate) fn new(inner: R, tracker: &'t Tracker<'a>) -> Self {
        TrackedReader { inner, tracker }
    }
}

impl<R: Read> Read for TrackedReader<'_, '_, R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.tracker.check_cancel()?;
        let n = self.inner.read(buf)?;
        self.tracker.add(n as u64);
        Ok(n)
    }
}

/// True if this I/O error was produced by a cancellation.
pub(crate) fn is_cancel(err: &io::Error) -> bool {
    err.get_ref().is_some_and(|e| e.is::<CancelledMarker>())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    struct Recorder {
        events: Mutex<Vec<Progress>>,
        cancel_after: u64,
    }

    impl Observer for Recorder {
        fn progress(&self, p: &Progress) {
            self.events.lock().unwrap().push(p.clone());
        }
        fn is_cancelled(&self) -> bool {
            self.events.lock().unwrap().last().is_some_and(|p| p.done >= self.cancel_after)
        }
    }

    #[test]
    fn throttles_and_finishes() {
        let rec = Recorder { events: Mutex::new(vec![]), cancel_after: u64::MAX };
        let t = Tracker::new(&rec, 3 * EMIT_EVERY);
        for _ in 0..(3 * EMIT_EVERY / 1024) {
            t.add(1024);
        }
        t.finish();
        let events = rec.events.lock().unwrap();
        assert_eq!(events.len(), 4); // three throttled + final
        assert_eq!(events.last().unwrap().done, 3 * EMIT_EVERY);
    }

    #[test]
    fn reader_stops_on_cancel() {
        let rec = Recorder { events: Mutex::new(vec![]), cancel_after: EMIT_EVERY };
        let t = Tracker::new(&rec, 0);
        let data = vec![0u8; 4 * EMIT_EVERY as usize];
        let mut r = TrackedReader::new(&data[..], &t);
        let err = io::copy(&mut r, &mut io::sink()).unwrap_err();
        assert!(is_cancel(&err));
    }
}

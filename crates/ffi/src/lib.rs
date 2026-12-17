//! C ABI for lockbox-core (decision D-009). The header `include/lockbox.h` is generated from
//! this file by cbindgen.
//!
//! Conventions:
//! - Strings are UTF-8, NUL-terminated. Strings returned through `char **` out-parameters are
//!   owned by the caller and must be released with `lb_string_free`.
//! - Every function returns an `LbStatus`; on failure `lb_last_error()` describes it.
//! - Options structs start with `struct_size`, set to `sizeof(the struct)`, so they can grow
//!   without breaking existing callers.
//! - Calls are synchronous; run them on a worker thread and cancel through an `LbCancel`.
//! - Rich results (inspection, listings, unlock reports) are returned as JSON.

#![allow(clippy::missing_safety_doc)]

use std::cell::RefCell;
use std::ffi::{CStr, CString, c_char, c_void};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

use lockbox_core::keys::{self, KeyKind};
use lockbox_core::{self as core, Compression, DecryptKey, EncryptKey, ExposeSecret, SecretString};

/// Bumped whenever the ABI changes incompatibly.
pub const LB_ABI_VERSION: u32 = 1;

/// Result of every call. Values match `lockbox_core::ErrorCode`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LbStatus {
    Ok = 0,
    Io = 1,
    InvalidInput = 2,
    OutputExists = 3,
    NotEncrypted = 4,
    WrongKey = 5,
    WrongPassphrase = 6,
    Corrupt = 7,
    InvalidKey = 8,
    Cancelled = 9,
    /// Post-quantum and classic keys can't be mixed in one file.
    MixedKeyKinds = 10,
    /// A NULL pointer, bad UTF-8 or a too-small `struct_size`.
    InvalidArgument = 100,
    /// An unexpected internal failure (a bug).
    Internal = 101,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LbCompression {
    None = 0,
    Gzip = 1,
    Xz = 2,
    Zstd = 3,
    Bzip2 = 4,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LbKeyKind {
    PostQuantum = 0,
    Classic = 1,
}

/// Called with progress; `current` is only valid during the call.
pub type LbProgressFn = Option<unsafe extern "C" fn(user: *mut c_void, done: u64, total: u64, current: *const c_char)>;

/// A cancellation flag that may be set from any thread.
pub struct LbCancel(AtomicBool);

#[repr(C)]
pub struct LbLockOptions {
    pub struct_size: u32,
    /// Files and folders to lock.
    pub inputs: *const *const c_char,
    pub n_inputs: usize,
    /// The file to create, e.g. "/home/me/Photos.tar.gz.age".
    pub output: *const c_char,
    /// Public keys. Ignored when `passphrase` is set.
    pub recipients: *const *const c_char,
    pub n_recipients: usize,
    /// Non-NULL: lock with this passphrase instead of public keys.
    pub passphrase: *const c_char,
    /// An `LbCompression` value.
    pub compression: i32,
    /// Compression level, or -1 for the default.
    pub level: i32,
    pub armor: bool,
    pub overwrite: bool,
}

#[repr(C)]
pub struct LbUnlockOptions {
    pub struct_size: u32,
    pub input: *const c_char,
    /// Existing folder to unlock into. Unused by `lb_list`.
    pub dest_dir: *const c_char,
    /// Contents of secret key files (plain or passphrase-protected).
    pub identities: *const *const c_char,
    pub n_identities: usize,
    /// Passphrase for protected key files, or NULL.
    pub identity_passphrase: *const c_char,
    /// Non-NULL: the file's passphrase (instead of keys).
    pub passphrase: *const c_char,
    /// Unlock into a new folder named after the file (recommended).
    pub into_subfolder: bool,
}

thread_local! {
    static LAST_ERROR: RefCell<CString> = RefCell::new(CString::default());
}

fn set_error(msg: impl Into<String>) {
    let msg = msg.into().replace('\0', " ");
    LAST_ERROR.with(|e| *e.borrow_mut() = CString::new(msg).unwrap_or_default());
}

fn fail(status: LbStatus, msg: impl Into<String>) -> LbStatus {
    set_error(msg);
    status
}

fn from_core(e: core::Error) -> LbStatus {
    set_error(e.to_string());
    match e.code() {
        core::ErrorCode::Io => LbStatus::Io,
        core::ErrorCode::InvalidInput => LbStatus::InvalidInput,
        core::ErrorCode::OutputExists => LbStatus::OutputExists,
        core::ErrorCode::NotEncrypted => LbStatus::NotEncrypted,
        core::ErrorCode::WrongKey => LbStatus::WrongKey,
        core::ErrorCode::WrongPassphrase => LbStatus::WrongPassphrase,
        core::ErrorCode::Corrupt => LbStatus::Corrupt,
        core::ErrorCode::InvalidKey => LbStatus::InvalidKey,
        core::ErrorCode::Cancelled => LbStatus::Cancelled,
        core::ErrorCode::MixedKeyKinds => LbStatus::MixedKeyKinds,
    }
}

/// Runs `f`, turning panics into `Internal` so they never cross the C boundary.
fn guard(f: impl FnOnce() -> Result<(), LbStatus>) -> LbStatus {
    set_error("");
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
        Ok(Ok(())) => LbStatus::Ok,
        Ok(Err(status)) => status,
        Err(_) => fail(LbStatus::Internal, "internal error"),
    }
}

unsafe fn opt_str<'a>(p: *const c_char, what: &str) -> Result<Option<&'a str>, LbStatus> {
    if p.is_null() {
        return Ok(None);
    }
    unsafe { CStr::from_ptr(p) }
        .to_str()
        .map(Some)
        .map_err(|_| fail(LbStatus::InvalidArgument, format!("{what} is not valid UTF-8")))
}

unsafe fn req_str<'a>(p: *const c_char, what: &str) -> Result<&'a str, LbStatus> {
    unsafe { opt_str(p, what) }?.ok_or_else(|| fail(LbStatus::InvalidArgument, format!("{what} is NULL")))
}

unsafe fn str_array(p: *const *const c_char, n: usize, what: &str) -> Result<Vec<String>, LbStatus> {
    if n == 0 {
        return Ok(Vec::new());
    }
    if p.is_null() {
        return Err(fail(LbStatus::InvalidArgument, format!("{what} is NULL")));
    }
    let items = unsafe { std::slice::from_raw_parts(p, n) };
    items.iter().map(|&s| unsafe { req_str(s, what) }.map(str::to_owned)).collect()
}

unsafe fn out_string(out: *mut *mut c_char, value: String) -> Result<(), LbStatus> {
    if out.is_null() {
        return Err(fail(LbStatus::InvalidArgument, "output pointer is NULL"));
    }
    let c = CString::new(value).map_err(|_| fail(LbStatus::Internal, "string contains NUL"))?;
    unsafe { *out = c.into_raw() };
    Ok(())
}

unsafe fn check_size<T>(p: *const T, what: &str) -> Result<&T, LbStatus> {
    if p.is_null() {
        return Err(fail(LbStatus::InvalidArgument, format!("{what} is NULL")));
    }
    // struct_size is the first field of every options struct.
    let size = unsafe { *(p as *const u32) } as usize;
    if size < std::mem::size_of::<T>() {
        return Err(fail(LbStatus::InvalidArgument, format!("{what}.struct_size is too small")));
    }
    Ok(unsafe { &*p })
}

struct Callback {
    f: LbProgressFn,
    user: *mut c_void,
    cancel: *const LbCancel,
}

impl core::Observer for Callback {
    fn progress(&self, p: &core::Progress) {
        if let Some(f) = self.f {
            let current = CString::new(p.current.replace('\0', "")).unwrap_or_default();
            unsafe { f(self.user, p.done, p.total, current.as_ptr()) };
        }
    }
    fn is_cancelled(&self) -> bool {
        !self.cancel.is_null() && unsafe { &*self.cancel }.0.load(Ordering::SeqCst)
    }
}

/// The ABI version this library implements (`LB_ABI_VERSION`).
#[unsafe(no_mangle)]
pub extern "C" fn lb_abi_version() -> u32 {
    LB_ABI_VERSION
}

/// The library version, e.g. "0.1.0". Static; do not free.
#[unsafe(no_mangle)]
pub extern "C" fn lb_version() -> *const c_char {
    static VERSION: &str = concat!(env!("CARGO_PKG_VERSION"), "\0");
    VERSION.as_ptr().cast()
}

/// Message for the last failed call on this thread. Valid until the next call; do not free.
#[unsafe(no_mangle)]
pub extern "C" fn lb_last_error() -> *const c_char {
    LAST_ERROR.with(|e| e.borrow().as_ptr())
}

/// Frees a string returned by this library. NULL is ignored.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lb_string_free(s: *mut c_char) {
    if !s.is_null() {
        drop(unsafe { CString::from_raw(s) });
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn lb_cancel_new() -> *mut LbCancel {
    Box::into_raw(Box::new(LbCancel(AtomicBool::new(false))))
}

/// Asks the operation using this token to stop. Safe to call from any thread.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lb_cancel_request(c: *const LbCancel) {
    if !c.is_null() {
        unsafe { &*c }.0.store(true, Ordering::SeqCst);
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn lb_cancel_free(c: *mut LbCancel) {
    if !c.is_null() {
        drop(unsafe { Box::from_raw(c) });
    }
}

/// Generates a key pair. `kind` is an `LbKeyKind` value. `protect_passphrase` (nullable)
/// protects the returned identity file. Both outputs must be freed with `lb_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lb_keygen(
    kind: i32,
    protect_passphrase: *const c_char,
    identity_out: *mut *mut c_char,
    recipient_out: *mut *mut c_char,
) -> LbStatus {
    guard(|| {
        let pair = keys::generate(match kind {
            x if x == LbKeyKind::PostQuantum as i32 => KeyKind::PostQuantum,
            x if x == LbKeyKind::Classic as i32 => KeyKind::Classic,
            x => return Err(fail(LbStatus::InvalidArgument, format!("unknown key kind {x}"))),
        })
        .map_err(from_core)?;
        let identity = match unsafe { opt_str(protect_passphrase, "protect_passphrase") }? {
            Some(p) => keys::protect_identity(&pair.identity, &SecretString::from(p.to_owned())).map_err(from_core)?,
            None => pair.identity.expose_secret().to_owned(),
        };
        unsafe { out_string(identity_out, identity) }?;
        unsafe { out_string(recipient_out, pair.recipient) }
    })
}

/// Returns the public key for an identity file's contents (plain or protected).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lb_recipient_of(
    identity: *const c_char,
    passphrase: *const c_char,
    recipient_out: *mut *mut c_char,
) -> LbStatus {
    guard(|| {
        let text = unsafe { req_str(identity, "identity") }?;
        let pass = unsafe { opt_str(passphrase, "passphrase") }?.map(|p| SecretString::from(p.to_owned()));
        let id = keys::load_identity(text, pass.as_ref()).map_err(from_core)?;
        unsafe { out_string(recipient_out, keys::recipient_of(&id).map_err(from_core)?) }
    })
}

/// Locks files. On success `output_out` (nullable) receives the created file's path.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lb_lock(
    opts: *const LbLockOptions,
    progress: LbProgressFn,
    user: *mut c_void,
    cancel: *const LbCancel,
    output_out: *mut *mut c_char,
) -> LbStatus {
    guard(|| {
        let o = unsafe { check_size(opts, "opts") }?;
        let inputs = unsafe { str_array(o.inputs, o.n_inputs, "inputs") }?;
        let output = unsafe { req_str(o.output, "output") }?;
        let key = match unsafe { opt_str(o.passphrase, "passphrase") }? {
            Some(p) => EncryptKey::Passphrase(SecretString::from(p.to_owned())),
            None => EncryptKey::Recipients(unsafe { str_array(o.recipients, o.n_recipients, "recipients") }?),
        };
        let mut lo = core::LockOptions::new(inputs.into_iter().map(PathBuf::from).collect(), output.into(), key);
        lo.compression = match o.compression {
            x if x == LbCompression::None as i32 => Compression::None,
            x if x == LbCompression::Gzip as i32 => Compression::Gzip,
            x if x == LbCompression::Xz as i32 => Compression::Xz,
            x if x == LbCompression::Zstd as i32 => Compression::Zstd,
            x if x == LbCompression::Bzip2 as i32 => Compression::Bzip2,
            x => return Err(fail(LbStatus::InvalidArgument, format!("unknown compression {x}"))),
        };
        lo.level = u32::try_from(o.level).ok();
        lo.armor = o.armor;
        lo.overwrite = o.overwrite;
        let s = core::lock(&lo, &Callback { f: progress, user, cancel }).map_err(from_core)?;
        if !output_out.is_null() {
            unsafe { out_string(output_out, s.output.to_string_lossy().into_owned()) }?;
        }
        Ok(())
    })
}

fn decrypt_key(o: &LbUnlockOptions) -> Result<DecryptKey, LbStatus> {
    if let Some(p) = unsafe { opt_str(o.passphrase, "passphrase") }? {
        return Ok(DecryptKey::Passphrase(SecretString::from(p.to_owned())));
    }
    let pass = unsafe { opt_str(o.identity_passphrase, "identity_passphrase") }?.map(|p| SecretString::from(p.to_owned()));
    let ids = unsafe { str_array(o.identities, o.n_identities, "identities") }?
        .iter()
        .map(|t| keys::load_identity(t, pass.as_ref()).map_err(from_core))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(DecryptKey::Identities(ids))
}

/// Unlocks a file. `report_out` (nullable) receives JSON:
/// `{"output": "...", "items": ["..."], "files": n, "dirs": n, "bytes": n, "warnings": ["..."]}`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lb_unlock(
    opts: *const LbUnlockOptions,
    progress: LbProgressFn,
    user: *mut c_void,
    cancel: *const LbCancel,
    report_out: *mut *mut c_char,
) -> LbStatus {
    guard(|| {
        let o = unsafe { check_size(opts, "opts") }?;
        let input = unsafe { req_str(o.input, "input") }?;
        let dest = unsafe { req_str(o.dest_dir, "dest_dir") }?;
        let mut uo = core::UnlockOptions::new(input.into(), dest.into(), decrypt_key(o)?);
        uo.into_subfolder = o.into_subfolder;
        let s = core::unlock(&uo, &Callback { f: progress, user, cancel }).map_err(from_core)?;
        if !report_out.is_null() {
            let items: Vec<String> = s.items.iter().map(|p| json_str(&p.to_string_lossy())).collect();
            let warnings: Vec<String> = s.report.warnings.iter().map(|w| json_str(&w.to_string())).collect();
            let json = format!(
                r#"{{"output":{},"items":[{}],"files":{},"dirs":{},"bytes":{},"warnings":[{}]}}"#,
                json_str(&s.output.to_string_lossy()),
                items.join(","),
                s.report.files,
                s.report.dirs,
                s.report.bytes,
                warnings.join(",")
            );
            unsafe { out_string(report_out, json) }?;
        }
        Ok(())
    })
}

/// Lists a file's contents as JSON: `[{"path": "...", "kind": "file|dir|link|other", "size": n}]`.
/// The whole file is read and verified.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lb_list(
    opts: *const LbUnlockOptions,
    progress: LbProgressFn,
    user: *mut c_void,
    cancel: *const LbCancel,
    json_out: *mut *mut c_char,
) -> LbStatus {
    guard(|| {
        let o = unsafe { check_size(opts, "opts") }?;
        let input = unsafe { req_str(o.input, "input") }?;
        let entries =
            core::list(input.as_ref(), &decrypt_key(o)?, &Callback { f: progress, user, cancel }).map_err(from_core)?;
        let items: Vec<String> = entries
            .iter()
            .map(|e| {
                let kind = match e.kind {
                    core::EntryKind::File => "file",
                    core::EntryKind::Dir => "dir",
                    core::EntryKind::Symlink => "link",
                    core::EntryKind::Other => "other",
                };
                format!(r#"{{"path":{},"kind":"{kind}","size":{}}}"#, json_str(&e.path), e.size)
            })
            .collect();
        unsafe { out_string(json_out, format!("[{}]", items.join(","))) }
    })
}

/// Inspects a file without a key. JSON: `{"protocol": "age", "needs": "identity|passphrase", "size": n}`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lb_inspect(path: *const c_char, json_out: *mut *mut c_char) -> LbStatus {
    guard(|| {
        let path = unsafe { req_str(path, "path") }?;
        let i = core::inspect(path.as_ref()).map_err(from_core)?;
        let needs = match i.requirement {
            core::KeyRequirement::Identity => "identity",
            core::KeyRequirement::Passphrase => "passphrase",
        };
        let json = format!(r#"{{"protocol":"{}","needs":"{needs}","size":{}}}"#, i.protocol.name(), i.size);
        unsafe { out_string(json_out, json) }
    })
}

/// Minimal JSON string encoder (avoids a JSON dependency, D-010).
fn json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ptr;

    #[test]
    fn json_escaping() {
        assert_eq!(json_str("a\"b\\c\nd\u{1}é"), r#""a\"b\\c\nd\u0001é""#);
    }

    #[test]
    fn null_arguments_are_rejected() {
        let status = unsafe { lb_inspect(ptr::null(), ptr::null_mut()) };
        assert_eq!(status, LbStatus::InvalidArgument);
        let msg = unsafe { CStr::from_ptr(lb_last_error()) }.to_str().unwrap();
        assert!(msg.contains("NULL"));
    }

    #[test]
    fn struct_size_is_checked() {
        let opts = LbUnlockOptions {
            struct_size: 4,
            input: ptr::null(),
            dest_dir: ptr::null(),
            identities: ptr::null(),
            n_identities: 0,
            identity_passphrase: ptr::null(),
            passphrase: ptr::null(),
            into_subfolder: true,
        };
        let status = unsafe { lb_unlock(&opts, None, ptr::null_mut(), ptr::null(), ptr::null_mut()) };
        assert_eq!(status, LbStatus::InvalidArgument);
    }

    #[test]
    fn status_values_match_core_codes() {
        assert_eq!(LbStatus::Cancelled as i32, core::ErrorCode::Cancelled as i32);
        assert_eq!(LbStatus::Io as i32, core::ErrorCode::Io as i32);
    }
}

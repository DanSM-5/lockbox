//! Confirming it's the device's owner before the private key is revealed or changed (D-038).
//! This is on top of the Lockbox passphrase, which still decrypts the key. A device without a
//! screen lock (or Windows Hello, or the Linux polkit rule) answers `NotSetUp`, and the UI goes
//! on with the passphrase alone.

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Owner {
    Confirmed,
    NotSetUp,
    Cancelled,
}

impl Owner {
    /// The Android plugin's answer.
    #[cfg_attr(not(any(target_os = "android", test)), expect(dead_code, reason = "Android only"))]
    pub fn from_name(name: &str) -> Self {
        match name {
            "confirmed" => Owner::Confirmed,
            "notSetUp" => Owner::NotSetUp,
            _ => Owner::Cancelled,
        }
    }
}

// ---------- Linux: polkit (the .deb and .rpm install the action; the AppImage can't) ----------

#[cfg(target_os = "linux")]
pub const POLKIT_ACTION: &str = "io.github.dansm5.lockbox.confirm-owner";

/// Asks polkit, which shows the desktop's own password dialog for the user's password.
#[cfg(target_os = "linux")]
pub fn confirm() -> Owner {
    use std::process::{Command, Stdio};
    let installed = Command::new("pkaction")
        .args(["--action-id", POLKIT_ACTION])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success());
    if !installed {
        return Owner::NotSetUp;
    }
    let Some(subject) = polkit_subject() else { return Owner::NotSetUp };
    match Command::new("pkcheck")
        .args(["--action-id", POLKIT_ACTION, "--process", &subject, "--allow-user-interaction"])
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .output()
    {
        Ok(out) if out.status.success() => Owner::Confirmed,
        Ok(out) => pkcheck_failure(&String::from_utf8_lossy(&out.stderr)),
        Err(_) => Owner::NotSetUp,
    }
}

/// Without an authentication agent (no desktop session) polkit can't ask: not set up.
#[cfg(target_os = "linux")]
fn pkcheck_failure(stderr: &str) -> Owner {
    if stderr.to_ascii_lowercase().contains("agent") { Owner::NotSetUp } else { Owner::Cancelled }
}

/// `pid,start-time,uid` for pkcheck (the race-free form): start time is field 22 of
/// /proc/self/stat, counted after the command name in parentheses, which may contain spaces.
#[cfg(target_os = "linux")]
fn polkit_subject() -> Option<String> {
    use std::os::unix::fs::MetadataExt;
    let stat = std::fs::read_to_string("/proc/self/stat").ok()?;
    let uid = std::fs::metadata("/proc/self").ok()?.uid();
    Some(format!("{},{},{uid}", std::process::id(), start_time(&stat)?))
}

#[cfg(target_os = "linux")]
fn start_time(stat: &str) -> Option<u64> {
    let after_name = &stat[stat.rfind(')')? + 2..];
    // Fields after the name start at field 3 (state); start time is field 22.
    after_name.split_whitespace().nth(22 - 3)?.parse().ok()
}

// ---------- Windows: Windows Hello ----------

/// Asks Windows Hello (PIN, face or fingerprint), with the prompt over the app's window.
#[cfg(windows)]
pub fn confirm(window: windows::Win32::Foundation::HWND, reason: &str) -> Owner {
    use windows::Security::Credentials::UI::{
        UserConsentVerificationResult as R, UserConsentVerifier, UserConsentVerifierAvailability,
    };
    use windows::Win32::System::WinRT::IUserConsentVerifierInterop;
    use windows::core::{HSTRING, factory};
    use windows_future::IAsyncOperation;

    let available = UserConsentVerifier::CheckAvailabilityAsync().and_then(|op| op.join());
    if available.ok() != Some(UserConsentVerifierAvailability::Available) {
        return Owner::NotSetUp;
    }
    let result = factory::<UserConsentVerifier, IUserConsentVerifierInterop>().and_then(|interop| {
        // SAFETY: `window` is the app's live window handle, from Tauri.
        let op: IAsyncOperation<R> = unsafe { interop.RequestVerificationForWindowAsync(window, &HSTRING::from(reason))? };
        op.join()
    });
    match result {
        Ok(r) if r == R::Verified => Owner::Confirmed,
        Ok(r) if r == R::DeviceNotPresent || r == R::NotConfiguredForUser || r == R::DisabledByPolicy => Owner::NotSetUp,
        _ => Owner::Cancelled,
    }
}

// ---------- macOS: LocalAuthentication (Touch ID or the account password) ----------

#[cfg(target_os = "macos")]
pub fn confirm(reason: &str) -> Owner {
    use block2::RcBlock;
    use objc2::runtime::Bool;
    use objc2_foundation::{NSError, NSString};
    use objc2_local_authentication::{LAContext, LAPolicy};

    let policy = LAPolicy::DeviceOwnerAuthentication;
    // SAFETY: plain LocalAuthentication calls; the reply block only sends on a channel.
    let context = unsafe { LAContext::new() };
    if unsafe { context.canEvaluatePolicy_error(policy) }.is_err() {
        return Owner::NotSetUp;
    }
    let (tx, rx) = std::sync::mpsc::channel();
    let reply = RcBlock::new(move |ok: Bool, _error: *mut NSError| {
        let _ = tx.send(ok.as_bool());
    });
    unsafe { context.evaluatePolicy_localizedReason_reply(policy, &NSString::from_str(reason), &reply) };
    match rx.recv() {
        Ok(true) => Owner::Confirmed,
        _ => Owner::Cancelled,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_from_android() {
        assert_eq!(Owner::from_name("confirmed"), Owner::Confirmed);
        assert_eq!(Owner::from_name("notSetUp"), Owner::NotSetUp);
        assert_eq!(Owner::from_name("cancelled"), Owner::Cancelled);
        assert_eq!(Owner::from_name("anything"), Owner::Cancelled);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn reads_the_process_start_time() {
        let stat = "4242 (my (odd) app) S 1 4242 4242 0 -1 4194560 100 0 0 0 1 2 0 0 20 0 3 0 987654 123 456";
        assert_eq!(start_time(stat), Some(987654));
        assert!(polkit_subject().is_some_and(|s| s.split(',').count() == 3));
        assert_eq!(pkcheck_failure("Error: No authentication agent found."), Owner::NotSetUp);
        assert_eq!(pkcheck_failure("Not authorized."), Owner::Cancelled);
    }
}

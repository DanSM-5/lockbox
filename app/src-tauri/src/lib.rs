//! Tauri backend: thin commands over lockbox-core. All real work happens in the core; this
//! layer adds the stored key, saved contacts, native dialogs and one-job-at-a-time control.

#[cfg(target_os = "android")]
mod android;
mod store;
mod owner;
mod qr;
mod temp;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use lockbox_core::keys::{self, KeyKind};
use lockbox_core::{
    self as core, Compression, DecryptKey, EncryptKey, Error, ExposeSecret, KeyRequirement, Observer,
    Progress, SecretString,
};
use serde::{Deserialize, Serialize};
use tauri::ipc::Channel;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;

use store::{Contact, Store};

/// An error as the UI sees it: a stable code to pick a friendly message, plus details.
#[derive(Debug, Serialize)]
pub struct UiError {
    code: &'static str,
    message: String,
}

impl From<Error> for UiError {
    fn from(e: Error) -> Self {
        let code = match &e {
            Error::Io { .. } => "io",
            Error::InvalidInput(_) => "invalidInput",
            Error::OutputExists(_) => "outputExists",
            Error::NotEncrypted => "notEncrypted",
            Error::WrongKey => "wrongKey",
            Error::WrongPassphrase => "wrongPassphrase",
            Error::Corrupt(_) => "corrupt",
            Error::InvalidKey(_) => "invalidKey",
            Error::Cancelled => "cancelled",
            Error::MixedKeyKinds => "mixedKeyKinds",
        };
        UiError { code, message: e.to_string() }
    }
}

impl UiError {
    fn new(code: &'static str, message: impl Into<String>) -> Self {
        UiError { code, message: message.into() }
    }
}

type CmdResult<T> = Result<T, UiError>;

pub struct AppState {
    store: Store,
    cancel: Arc<AtomicBool>,
    busy: Arc<AtomicBool>,
}

/// Marks the app busy for one job; refuses a second concurrent job.
struct JobGuard(Arc<AtomicBool>);

impl JobGuard {
    fn start(state: &AppState) -> CmdResult<Self> {
        if state.busy.swap(true, Ordering::SeqCst) {
            return Err(UiError::new("busy", "another job is still running"));
        }
        state.cancel.store(false, Ordering::SeqCst);
        Ok(JobGuard(state.busy.clone()))
    }
}

impl Drop for JobGuard {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

/// Forwards core progress to the UI over a Tauri channel.
struct ChannelObserver {
    channel: Channel<ProgressMsg>,
    cancel: Arc<AtomicBool>,
}

#[derive(Clone, Serialize)]
struct ProgressMsg {
    done: u64,
    total: u64,
    current: String,
}

impl Observer for ChannelObserver {
    fn progress(&self, p: &Progress) {
        let _ = self.channel.send(ProgressMsg { done: p.done, total: p.total, current: p.current.clone() });
    }
    fn is_cancelled(&self) -> bool {
        self.cancel.load(Ordering::SeqCst)
    }
}

fn secret(s: String) -> SecretString {
    SecretString::from(s)
}

/// Runs blocking work off the async runtime's threads.
async fn blocking<T: Send + 'static>(f: impl FnOnce() -> CmdResult<T> + Send + 'static) -> CmdResult<T> {
    tauri::async_runtime::spawn_blocking(f).await.map_err(|e| UiError::new("internal", e.to_string()))?
}

// ---------- app & keys ----------

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AppInfo {
    version: &'static str,
    /// "android" or "desktop": the UI adapts its file flow (D-025) and layout (D-028).
    platform: &'static str,
    config_dir: String,
    has_key: bool,
    my_public_key: Option<String>,
    contacts: Vec<ContactView>,
    /// Stored UI preferences; the UI validates them and applies defaults.
    preferences: std::collections::BTreeMap<String, serde_json::Value>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ContactView {
    label: String,
    key: String,
    always: bool,
    kind: &'static str,
    fingerprint: String,
}

fn contact_views(contacts: &[Contact]) -> Vec<ContactView> {
    contacts
        .iter()
        .map(|c| ContactView {
            label: c.label.clone(),
            key: c.key.clone(),
            always: c.always,
            kind: keys::recipient_kind(&c.key).map(KeyKind::name).unwrap_or("invalid"),
            fingerprint: keys::fingerprint(&c.key),
        })
        .collect()
}

#[tauri::command]
fn app_info(state: State<AppState>) -> AppInfo {
    let s = state.store.load();
    AppInfo {
        version: core::VERSION,
        platform: if cfg!(target_os = "android") { "android" } else { "desktop" },
        config_dir: state.store.dir().display().to_string(),
        has_key: state.store.has_identity(),
        my_public_key: s.my_public_key.clone(),
        contacts: contact_views(&s.contacts),
        preferences: s.preferences,
    }
}

#[tauri::command]
async fn create_key(state: State<'_, AppState>, passphrase: String) -> CmdResult<String> {
    let pair = keys::generate(KeyKind::PostQuantum)?;
    Ok(state.store.save_identity(&pair.identity, &secret(passphrase), false)?)
}

/// Imports an existing secret key (plain, or protected with `current_passphrase`) and stores
/// it protected with `new_passphrase`.
#[tauri::command]
async fn import_key(
    state: State<'_, AppState>,
    text: String,
    current_passphrase: Option<String>,
    new_passphrase: String,
    replace: bool,
) -> CmdResult<String> {
    let id = load_import(&text, current_passphrase.map(secret))?;
    if keys::recipient_kind(&keys::recipient_of(&id)?)? == KeyKind::Ssh {
        return Err(UiError::new("sshOwnKey", "SSH keys can't be used as your own key"));
    }
    Ok(state.store.save_identity(&id, &secret(new_passphrase), replace)?)
}

/// Loads a key being imported: plain, protected with a passphrase, or a key transfer (D-035),
/// whose code may be typed in lowercase, with spaces, O for 0…
fn load_import(text: &str, current: Option<SecretString>) -> CmdResult<SecretString> {
    match keys::load_identity(text.trim(), current.as_ref()) {
        Err(Error::WrongPassphrase) if current.is_some() => {
            let typed = current.as_ref().map(|c| c.expose_secret().to_owned()).unwrap_or_default();
            match core::share::normalize_code(&typed) {
                Some(code) if code.expose_secret() != typed => Ok(keys::load_identity(text.trim(), Some(&code))?),
                _ => Err(Error::WrongPassphrase.into()),
            }
        }
        other => Ok(other?),
    }
}

/// The QR code for a public key (yours or a saved one), D-034.
#[tauri::command]
async fn recipient_qr(recipient: String) -> CmdResult<qr::QrView> {
    qr::for_recipient(&recipient)
}

/// Confirms it's the device's owner before revealing or changing the private key (D-038).
#[tauri::command]
async fn confirm_owner(app: AppHandle, title: String, reason: String) -> CmdResult<owner::Owner> {
    #[cfg(target_os = "android")]
    return blocking(move || app.state::<android::Bridge>().confirm_owner(&title, &reason)).await;
    #[cfg(windows)]
    {
        let _ = title;
        let window = app.webview_windows().into_values().next().and_then(|w| w.hwnd().ok());
        return Ok(match window {
            Some(hwnd) => {
                // HWND isn't Send; pass it as an address to the blocking thread.
                let raw = hwnd.0 as usize;
                blocking(move || Ok(owner::confirm(windows::Win32::Foundation::HWND(raw as _), &reason))).await?
            }
            None => owner::Owner::NotSetUp,
        });
    }
    #[cfg(target_os = "macos")]
    {
        let _ = (app, title);
        return blocking(move || Ok(owner::confirm(&reason))).await;
    }
    #[cfg(target_os = "linux")]
    {
        let _ = (app, title, reason);
        return blocking(|| Ok(owner::confirm())).await;
    }
    #[allow(unreachable_code)]
    Ok(owner::Owner::NotSetUp)
}

/// A private key transfer (D-035): the one-time code to show and the QR code holding the key
/// sealed with it. The key itself never reaches the UI.
#[derive(Serialize)]
struct TransferView {
    code: String,
    qr: qr::QrView,
}

#[tauri::command]
async fn start_transfer(state: State<'_, AppState>, passphrase: String) -> CmdResult<TransferView> {
    let (code, sealed) = seal_my_key(&state.store, passphrase)?;
    Ok(TransferView { code: code.expose_secret().to_owned(), qr: qr::for_transfer(&sealed)? })
}

/// Unlocks your key and seals it for transfer with a new code: (code, sealed transfer).
fn seal_my_key(store: &Store, passphrase: String) -> CmdResult<(SecretString, String)> {
    let id = store.unlock_identity(&secret(passphrase))?;
    let code = core::share::new_transfer_code()?;
    let sealed = core::share::seal_transfer(&id, &code)?;
    Ok((code, sealed))
}

/// The QR code for the secret key on the backup sheet, from the text reveal_secret_key gave.
#[tauri::command]
async fn secret_qr(text: String) -> CmdResult<qr::QrView> {
    qr::for_secret(&secret(text))
}

/// Pictures bigger than this aren't read (a phone photo is well under it).
const PICTURE_MAX: u64 = 64 * 1024 * 1024;

/// Desktop: lets the person pick a picture and returns its bytes for the WebView to decode
/// (D-037). Empty if they closed the picker.
#[tauri::command]
async fn pick_picture(app: AppHandle, title: String, pictures: String) -> CmdResult<tauri::ipc::Response> {
    #[cfg(target_os = "android")]
    {
        let _ = (app, title, pictures);
        Err(UiError::new("notSupported", "Android reads pictures in its plugin"))
    }
    #[cfg(not(target_os = "android"))]
    blocking(move || {
        let picked = one(
            app.dialog()
                .file()
                .set_title(title)
                .add_filter(pictures, &["png", "jpg", "jpeg", "webp", "gif", "bmp"])
                .blocking_pick_file(),
        );
        let Some(path) = picked else { return Ok(tauri::ipc::Response::new(Vec::new())) };
        let io = |e: std::io::Error| UiError::new("io", e.to_string());
        if std::fs::metadata(&path).map_err(io)?.len() > PICTURE_MAX {
            return Err(UiError::new("noQr", "the picture is too big"));
        }
        Ok(tauri::ipc::Response::new(std::fs::read(&path).map_err(io)?))
    })
    .await
}

/// Desktop: finds a QR code in grayscale pixels (raw body; size in the x-width and x-height
/// headers) and returns its text, or None.
#[tauri::command]
async fn decode_qr(request: tauri::ipc::Request<'_>) -> CmdResult<Option<String>> {
    let size = |name: &str| -> CmdResult<usize> {
        request
            .headers()
            .get(name)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.parse().ok())
            .ok_or_else(|| UiError::new("generic", format!("missing {name}")))
    };
    let (width, height) = (size("x-width")?, size("x-height")?);
    let tauri::ipc::InvokeBody::Raw(pixels) = request.body() else {
        return Err(UiError::new("generic", "expected the picture's pixels"));
    };
    #[cfg(not(target_os = "android"))]
    {
        let pixels = pixels.clone();
        blocking(move || qr::decode_gray(width, height, &pixels)).await
    }
    #[cfg(target_os = "android")]
    {
        let _ = (width, height, pixels);
        Err(UiError::new("notSupported", "Android reads pictures in its plugin"))
    }
}

/// Android: lets the person pick a picture and reads a QR code in it (ZXing, D-037).
#[derive(Serialize, Default)]
#[serde(rename_all = "camelCase")]
struct PictureScan {
    cancelled: bool,
    text: Option<String>,
}

#[tauri::command]
async fn scan_picture(app: AppHandle) -> CmdResult<PictureScan> {
    #[cfg(target_os = "android")]
    return blocking(move || {
        let (cancelled, text) = app.state::<android::Bridge>().scan_picture()?;
        Ok(PictureScan { cancelled, text })
    })
    .await;
    #[cfg(not(target_os = "android"))]
    {
        let _ = app;
        Err(UiError::new("notSupported", "desktop decodes pictures in the WebView"))
    }
}

/// Android: the result of scanning with the camera.
#[derive(Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
struct CameraScan {
    text: Option<String>,
    cancelled: bool,
    /// The person didn't allow the camera.
    denied: bool,
    /// No camera could be opened.
    no_camera: bool,
}

#[tauri::command]
async fn scan_camera(app: AppHandle, hint: String, cancel: String) -> CmdResult<CameraScan> {
    #[cfg(target_os = "android")]
    return blocking(move || app.state::<android::Bridge>().scan_camera(&hint, &cancel)).await;
    #[cfg(not(target_os = "android"))]
    {
        let _ = (app, hint, cancel);
        Err(UiError::new("notSupported", "only Android scans with the camera"))
    }
}

/// What a scanned QR code holds, so the UI can offer the next step.
#[tauri::command]
fn classify_scan(state: State<AppState>, text: String) -> qr::ScanView {
    qr::classify(&text, state.store.load().my_public_key.as_deref())
}

/// Key files are a few KB: anything much bigger isn't one.
const KEY_FILE_MAX: u64 = 256 * 1024;

/// The text of a key file (a secret key, or a protected key file), for import_key to check.
fn read_key_text(path: &std::path::Path) -> CmdResult<String> {
    let io = |e: std::io::Error| UiError::new("io", e.to_string());
    let invalid = || UiError::new("invalidKey", "not a key file");
    if std::fs::metadata(path).map_err(io)?.len() > KEY_FILE_MAX {
        return Err(invalid());
    }
    String::from_utf8(std::fs::read(path).map_err(io)?).map_err(|_| invalid())
}

/// Lets the person pick a key file and returns its text, or None if they closed the picker.
#[tauri::command]
async fn read_key_file(app: AppHandle, title: String) -> CmdResult<Option<String>> {
    #[cfg(target_os = "android")]
    {
        let _ = title;
        return blocking(move || {
            let bridge = app.state::<android::Bridge>();
            let picked = bridge.pick_files(false)?;
            let text = picked.first().map(|p| read_key_text(std::path::Path::new(p))).transpose();
            bridge.discard(&picked);
            text
        })
        .await;
    }
    #[cfg(not(target_os = "android"))]
    blocking(move || match one(app.dialog().file().set_title(title).blocking_pick_file()) {
        Some(p) => read_key_text(std::path::Path::new(&p)).map(Some),
        None => Ok(None),
    })
    .await
}

#[tauri::command]
async fn change_passphrase(state: State<'_, AppState>, old: String, new: String) -> CmdResult<()> {
    Ok(state.store.change_passphrase(&secret(old), &secret(new))?)
}

/// The secret key in plain text, for the printable backup page (which the UI composes).
#[tauri::command]
async fn reveal_secret_key(state: State<'_, AppState>, passphrase: String) -> CmdResult<String> {
    let id = state.store.unlock_identity(&secret(passphrase))?;
    Ok(store::secret_key_text(&id)?)
}

/// Saves a copy of the passphrase-protected key file wherever the user picks (e.g. a USB stick).
#[tauri::command]
async fn export_protected_key(app: AppHandle, state: State<'_, AppState>, title: String) -> CmdResult<Option<String>> {
    let src = state.store.identity_path();
    #[cfg(target_os = "android")]
    {
        let _ = title;
        return blocking(move || app.state::<android::Bridge>().save_file(&src, "lockbox-key.age")).await;
    }
    #[cfg(not(target_os = "android"))]
    {
        let picked = blocking({
            let app = app.clone();
            move || Ok(app.dialog().file().set_title(title).set_file_name("lockbox-key.age").blocking_save_file())
        })
        .await?;
        let Some(dest) = picked.and_then(|p| p.into_path().ok()) else { return Ok(None) };
        std::fs::copy(&src, &dest).map_err(|e| Error::Io { path: Some(dest.clone()), source: e })?;
        Ok(Some(dest.display().to_string()))
    }
}

#[tauri::command]
fn add_contact(state: State<AppState>, label: String, key: String, always: bool) -> CmdResult<Vec<ContactView>> {
    let key = key.trim().to_owned();
    let label = label.trim().to_owned();
    if label.is_empty() {
        return Err(UiError::new("missingLabel", "give the key a name"));
    }
    keys::recipient_kind(&key)?;
    let mut s = state.store.load();
    if s.contacts.iter().any(|c| c.key == key) || s.my_public_key.as_deref() == Some(key.as_str()) {
        return Err(UiError::new("duplicate", "this key is already saved"));
    }
    s.contacts.push(Contact { label, key, always });
    state.store.save(&s)?;
    Ok(contact_views(&s.contacts))
}

#[tauri::command]
fn remove_contact(state: State<AppState>, key: String) -> CmdResult<Vec<ContactView>> {
    let mut s = state.store.load();
    s.contacts.retain(|c| c.key != key);
    state.store.save(&s)?;
    Ok(contact_views(&s.contacts))
}

#[tauri::command]
fn set_contact_always(state: State<AppState>, key: String, always: bool) -> CmdResult<Vec<ContactView>> {
    let mut s = state.store.load();
    for c in s.contacts.iter_mut().filter(|c| c.key == key) {
        c.always = always;
    }
    state.store.save(&s)?;
    Ok(contact_views(&s.contacts))
}

/// Stores one UI preference (D-021); `null` resets it to the default.
#[tauri::command]
fn set_preference(state: State<AppState>, key: String, value: serde_json::Value) -> CmdResult<()> {
    let mut s = state.store.load();
    s.set_preference(&key, value)?;
    Ok(state.store.save(&s)?)
}

// ---------- dialogs ----------

fn paths(v: Option<Vec<tauri_plugin_dialog::FilePath>>) -> Vec<String> {
    v.unwrap_or_default()
        .into_iter()
        .filter_map(|p| p.into_path().ok())
        .map(|p| p.display().to_string())
        .collect()
}

fn one(p: Option<tauri_plugin_dialog::FilePath>) -> Option<String> {
    p.and_then(|p| p.into_path().ok()).map(|p| p.display().to_string())
}

// Dialog titles and filter names come from the UI, already translated (D-020).

#[tauri::command]
async fn pick_files(app: AppHandle, title: String) -> CmdResult<Vec<String>> {
    #[cfg(target_os = "android")]
    {
        let _ = title;
        return blocking(move || app.state::<android::Bridge>().pick_files(true)).await;
    }
    #[cfg(not(target_os = "android"))]
    blocking(move || Ok(paths(app.dialog().file().set_title(title).blocking_pick_files()))).await
}

#[tauri::command]
async fn pick_folders(app: AppHandle, title: String) -> CmdResult<Vec<String>> {
    // Android has no folder picker in the dialog plugin; our own plugin replaces it (D-025).
    #[cfg(target_os = "android")]
    {
        let _ = title;
        return blocking(move || app.state::<android::Bridge>().pick_folder()).await;
    }
    #[cfg(not(target_os = "android"))]
    blocking(move || Ok(paths(app.dialog().file().set_title(title).blocking_pick_folders()))).await
}

#[tauri::command]
async fn pick_locked_file(app: AppHandle, title: String, locked_files: String, all_files: String) -> CmdResult<Option<String>> {
    #[cfg(target_os = "android")]
    {
        let _ = (title, locked_files, all_files);
        return blocking(move || Ok(app.state::<android::Bridge>().pick_files(false)?.into_iter().next())).await;
    }
    #[cfg(not(target_os = "android"))]
    blocking(move || {
        Ok(one(
            app.dialog()
                .file()
                .set_title(title)
                .add_filter(locked_files, &["age"])
                .add_filter(all_files, &["*"])
                .blocking_pick_file(),
        ))
    })
    .await
}

#[tauri::command]
async fn pick_folder(app: AppHandle, title: String, start: Option<String>) -> CmdResult<Option<String>> {
    // On Android the destination is chosen after unlocking (export_folder).
    #[cfg(target_os = "android")]
    {
        let _ = (app, title, start);
        Err(UiError::new("notSupported", "choose the folder after unlocking"))
    }
    #[cfg(not(target_os = "android"))]
    blocking(move || {
        let mut d = app.dialog().file().set_title(title);
        if let Some(s) = start {
            d = d.set_directory(s);
        }
        Ok(one(d.blocking_pick_folder()))
    })
    .await
}

#[tauri::command]
async fn pick_save_file(app: AppHandle, title: String, dir: String, name: String) -> CmdResult<Option<String>> {
    #[cfg(target_os = "android")]
    {
        let _ = (app, title, dir, name);
        Err(UiError::new("notSupported", "the locked file is saved after locking (save_file)"))
    }
    #[cfg(not(target_os = "android"))]
    blocking(move || Ok(one(app.dialog().file().set_title(title).set_directory(dir).set_file_name(name).blocking_save_file())))
        .await
}

// ---------- Android: saving results out of app storage (D-025) ----------

/// Lets the person save a copy of a locked file waiting in app storage. None if cancelled.
#[tauri::command]
async fn save_file(app: AppHandle, path: String) -> CmdResult<Option<String>> {
    #[cfg(target_os = "android")]
    return blocking(move || {
        let p = PathBuf::from(&path);
        let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        app.state::<android::Bridge>().save_file(&p, &name)
    })
    .await;
    #[cfg(not(target_os = "android"))]
    {
        let _ = (app, path);
        Err(UiError::new("notSupported", "desktop saves in place"))
    }
}

/// Copies an unlocked folder from app storage into a new folder inside one the person picks.
#[tauri::command]
async fn export_folder(app: AppHandle, path: String) -> CmdResult<Option<String>> {
    #[cfg(target_os = "android")]
    return blocking(move || app.state::<android::Bridge>().export_folder(Path::new(&path))).await;
    #[cfg(not(target_os = "android"))]
    {
        let _ = (app, path);
        Err(UiError::new("notSupported", "desktop unlocks in place"))
    }
}

/// Android: makes the status and navigation bar icons readable on the app's theme.
#[tauri::command]
async fn set_system_bars(app: AppHandle, dark: bool) -> CmdResult<()> {
    #[cfg(target_os = "android")]
    return blocking(move || app.state::<android::Bridge>().set_system_bars(dark)).await;
    #[cfg(not(target_os = "android"))]
    {
        let _ = (app, dark);
        Ok(())
    }
}

/// Android: opens the share sheet with text (a public key).
#[tauri::command]
async fn share_text(app: AppHandle, text: String, title: String) -> CmdResult<()> {
    #[cfg(target_os = "android")]
    return blocking(move || app.state::<android::Bridge>().share_text(&text, &title)).await;
    #[cfg(not(target_os = "android"))]
    {
        let _ = (app, text, title);
        Err(UiError::new("notSupported", "desktop copies to the clipboard"))
    }
}

/// Android: screen on at full brightness while a QR code shows; `secure` blocks screenshots.
#[tauri::command]
async fn qr_screen(app: AppHandle, on: bool, secure: bool) -> CmdResult<()> {
    #[cfg(target_os = "android")]
    return blocking(move || app.state::<android::Bridge>().qr_screen(on, secure)).await;
    #[cfg(not(target_os = "android"))]
    {
        let _ = (app, on, secure);
        Ok(())
    }
}

/// Deletes the temporary copies that `paths` belong to (Android); nothing on desktop.
#[tauri::command]
fn discard_temp(app: AppHandle, paths: Vec<String>) {
    #[cfg(target_os = "android")]
    app.state::<android::Bridge>().discard(&paths);
    #[cfg(not(target_os = "android"))]
    let _ = (app, paths);
}

// ---------- lock ----------

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Item {
    path: String,
    name: String,
    is_dir: bool,
    size: u64,
    files: u64,
}

fn measure(p: &Path) -> (u64, u64) {
    let Ok(meta) = std::fs::symlink_metadata(p) else { return (0, 0) };
    if meta.is_file() {
        return (meta.len(), 1);
    }
    if !meta.is_dir() {
        return (0, 0);
    }
    let mut total = (0, 0);
    for e in std::fs::read_dir(p).into_iter().flatten().flatten() {
        let (s, f) = measure(&e.path());
        total.0 += s;
        total.1 += f;
    }
    total
}

/// Names and sizes of the selected items (folders are measured recursively).
#[tauri::command]
async fn describe(paths: Vec<String>) -> CmdResult<Vec<Item>> {
    blocking(move || {
        Ok(paths
            .into_iter()
            .map(|path| {
                let p = PathBuf::from(&path);
                let (size, files) = measure(&p);
                Item {
                    name: p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| path.clone()),
                    is_dir: p.is_dir(),
                    path,
                    size,
                    files,
                }
            })
            .collect())
    })
    .await
}

#[derive(Serialize)]
struct Suggestion {
    dir: String,
    name: String,
}

/// Where to save a new locked file by default: next to the first item, with a name that is free.
#[tauri::command]
fn suggest_output(app: AppHandle, inputs: Vec<String>, compression: String) -> CmdResult<Suggestion> {
    let c: Compression = compression.parse().map_err(|m| UiError::new("invalidInput", m))?;
    let inputs: Vec<PathBuf> = inputs.into_iter().map(PathBuf::from).collect();
    if inputs.is_empty() {
        return Err(UiError::new("invalidInput", "nothing selected"));
    }
    // Android: locked files wait in app storage until the person saves them (D-025).
    #[cfg(target_os = "android")]
    let dir = app.state::<android::Bridge>().out_dir()?;
    #[cfg(not(target_os = "android"))]
    let dir = {
        let _ = app;
        inputs[0].parent().map(Path::to_path_buf).unwrap_or_default()
    };
    let name = core::naming::locked_file_name(&core::naming::suggest_base_name(&inputs), c, "age");
    let free = core::naming::unique_path(&dir, &name);
    Ok(Suggestion {
        dir: dir.display().to_string(),
        name: free.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or(name),
    })
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LockRequest {
    inputs: Vec<String>,
    output: String,
    compression: String,
    /// Public keys to lock for (may include the person's own key).
    recipients: Vec<String>,
    /// Lock with a passphrase instead of keys.
    passphrase: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct LockResult {
    output: String,
    files: u64,
    bytes_in: u64,
    bytes_out: u64,
}

#[tauri::command]
async fn lock(state: State<'_, AppState>, req: LockRequest, on_progress: Channel<ProgressMsg>) -> CmdResult<LockResult> {
    let guard = JobGuard::start(&state)?;
    let compression: Compression = req.compression.parse().map_err(|m| UiError::new("invalidInput", m))?;
    let key = match req.passphrase {
        Some(p) => EncryptKey::Passphrase(secret(p)),
        None => EncryptKey::Recipients(req.recipients),
    };
    let mut opts = core::LockOptions::new(
        req.inputs.into_iter().map(PathBuf::from).collect(),
        PathBuf::from(req.output),
        key,
    );
    opts.compression = compression;
    let observer = ChannelObserver { channel: on_progress, cancel: state.cancel.clone() };
    blocking(move || {
        let _guard = guard;
        let s = core::lock(&opts, &observer)?;
        Ok(LockResult { output: s.output.display().to_string(), files: s.files, bytes_in: s.bytes_in, bytes_out: s.bytes_out })
    })
    .await
}

// ---------- unlock ----------

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct FileInfo {
    name: String,
    dir: String,
    needs: &'static str,
    size: u64,
}

#[tauri::command]
async fn inspect_file(path: String) -> CmdResult<FileInfo> {
    blocking(move || {
        let p = PathBuf::from(&path);
        let i = core::inspect(&p)?;
        Ok(FileInfo {
            name: p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
            dir: p.parent().map(|d| d.display().to_string()).unwrap_or_default(),
            needs: match i.requirement {
                KeyRequirement::Identity => "key",
                KeyRequirement::Passphrase => "passphrase",
            },
            size: i.size,
        })
    })
    .await
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct OpenRequest {
    path: String,
    /// The file's passphrase (passphrase-locked files).
    passphrase: Option<String>,
    /// The passphrase of the person's stored key (key-locked files).
    key_passphrase: Option<String>,
}

fn decrypt_key(state: &AppState, req: &OpenRequest) -> CmdResult<DecryptKey> {
    if let Some(p) = &req.passphrase {
        return Ok(DecryptKey::Passphrase(secret(p.clone())));
    }
    if !state.store.has_identity() {
        return Err(UiError::new("noKey", "you don't have a key yet"));
    }
    let pass = req.key_passphrase.clone().ok_or_else(|| UiError::new("wrongPassphrase", "passphrase needed"))?;
    Ok(DecryptKey::Identities(vec![state.store.unlock_identity(&secret(pass))?]))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct UnlockResult {
    output: String,
    files: u64,
    warnings: Vec<WarningView>,
}

/// An unlock warning as data, for the UI to describe in the user's language.
#[derive(Serialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
struct WarningView {
    kind: &'static str,
    path: String,
    /// The new name, for `renamed`.
    to: Option<String>,
}

impl From<&core::Warning> for WarningView {
    fn from(w: &core::Warning) -> Self {
        let to = match w {
            core::Warning::Renamed { to, .. } => Some(to.clone()),
            _ => None,
        };
        WarningView { kind: w.kind(), path: w.path().to_owned(), to }
    }
}

#[tauri::command]
async fn unlock(
    state: State<'_, AppState>,
    req: OpenRequest,
    dest: String,
    on_progress: Channel<ProgressMsg>,
) -> CmdResult<UnlockResult> {
    let guard = JobGuard::start(&state)?;
    let key = decrypt_key(&state, &req)?;
    let opts = core::UnlockOptions::new(PathBuf::from(&req.path), PathBuf::from(dest), key);
    let observer = ChannelObserver { channel: on_progress, cancel: state.cancel.clone() };
    blocking(move || {
        let _guard = guard;
        let s = core::unlock(&opts, &observer)?;
        Ok(UnlockResult {
            output: s.output.display().to_string(),
            files: s.report.files,
            warnings: s.report.warnings.iter().map(WarningView::from).collect(),
        })
    })
    .await
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ListEntry {
    path: String,
    is_dir: bool,
    size: u64,
}

/// Lists the contents (and verifies the whole file).
#[tauri::command]
async fn list_contents(state: State<'_, AppState>, req: OpenRequest, on_progress: Channel<ProgressMsg>) -> CmdResult<Vec<ListEntry>> {
    let guard = JobGuard::start(&state)?;
    let key = decrypt_key(&state, &req)?;
    let observer = ChannelObserver { channel: on_progress, cancel: state.cancel.clone() };
    blocking(move || {
        let _guard = guard;
        Ok(core::list(Path::new(&req.path), &key, &observer)?
            .into_iter()
            .map(|e| ListEntry { path: e.path, is_dir: e.kind == core::EntryKind::Dir, size: e.size })
            .collect())
    })
    .await
}

#[tauri::command]
fn cancel_job(state: State<AppState>) {
    state.cancel.store(true, Ordering::SeqCst);
}

/// Shows a file or folder in the system file manager.
#[tauri::command]
fn open_path(path: String) -> CmdResult<()> {
    let program = if cfg!(windows) {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    std::process::Command::new(program)
        .arg(&path)
        .spawn()
        .map(|_| ())
        .map_err(|e| UiError::new("io", format!("couldn't open {path}: {e}")))
}

/// Paths given on the command line (e.g. double-clicking a .age file), for the UI to pick up.
/// On Android: files shared with Lockbox (Share menu, "Open with") since the last call.
#[tauri::command]
async fn startup_files(app: AppHandle) -> CmdResult<Vec<String>> {
    #[cfg(target_os = "android")]
    return blocking(move || app.state::<android::Bridge>().take_shared()).await;
    #[cfg(not(target_os = "android"))]
    {
        let _ = app;
        Ok(std::env::args().skip(1).filter(|a| !a.starts_with('-') && Path::new(a).exists()).collect())
    }
}

/// Android: prints the current page (the key backup) with the system print service.
#[tauri::command]
async fn print_page(app: AppHandle, title: String) -> CmdResult<()> {
    #[cfg(target_os = "android")]
    return blocking(move || app.state::<android::Bridge>().print(&title)).await;
    #[cfg(not(target_os = "android"))]
    {
        let _ = (app, title);
        Err(UiError::new("notSupported", "desktop prints with window.print()"))
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default().plugin(tauri_plugin_dialog::init());
    #[cfg(target_os = "android")]
    let builder = builder.plugin(android::init());
    builder
        .setup(|app| {
            let dir = app.path().app_config_dir()?;
            app.manage(AppState {
                store: Store::new(dir),
                cancel: Arc::new(AtomicBool::new(false)),
                busy: Arc::new(AtomicBool::new(false)),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            app_info,
            create_key,
            import_key,
            read_key_file,
            recipient_qr,
            secret_qr,
            start_transfer,
            confirm_owner,
            share_text,
            pick_picture,
            decode_qr,
            scan_picture,
            scan_camera,
            classify_scan,
            qr_screen,
            change_passphrase,
            reveal_secret_key,
            export_protected_key,
            add_contact,
            remove_contact,
            set_contact_always,
            set_preference,
            pick_files,
            pick_folders,
            pick_locked_file,
            pick_folder,
            pick_save_file,
            save_file,
            export_folder,
            discard_temp,
            set_system_bars,
            describe,
            suggest_output,
            lock,
            inspect_file,
            unlock,
            list_contents,
            cancel_job,
            open_path,
            startup_files,
            print_page,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Lockbox");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn errors_map_to_stable_codes() {
        assert_eq!(UiError::from(Error::WrongPassphrase).code, "wrongPassphrase");
        assert_eq!(UiError::from(Error::Corrupt("x".into())).code, "corrupt");
        assert_eq!(UiError::from(Error::Cancelled).code, "cancelled");
    }

    #[test]
    fn warnings_become_data() {
        let w = core::Warning::Renamed { path: "a/CON".into(), to: "a/_CON".into() };
        assert_eq!(WarningView::from(&w), WarningView { kind: "renamed", path: "a/CON".into(), to: Some("a/_CON".into()) });
        assert_eq!(UiError::from(Error::MixedKeyKinds).code, "mixedKeyKinds");
    }

    #[test]
    fn measures_folders() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("a")).unwrap();
        std::fs::write(dir.path().join("a/x"), b"12345").unwrap();
        std::fs::write(dir.path().join("y"), b"123").unwrap();
        assert_eq!(measure(dir.path()), (8, 2));
    }

    #[test]
    fn job_guard_allows_one_job() {
        let state = AppState {
            store: Store::new(PathBuf::from("/nonexistent")),
            cancel: Arc::new(AtomicBool::new(true)),
            busy: Arc::new(AtomicBool::new(false)),
        };
        let g = JobGuard::start(&state).unwrap();
        assert!(!state.cancel.load(Ordering::SeqCst), "a new job clears an old cancel");
        assert!(JobGuard::start(&state).is_err());
        drop(g);
        assert!(JobGuard::start(&state).is_ok());
    }

    #[test]
    fn transfers_need_your_passphrase_and_open_with_the_code() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path().to_path_buf());
        let kp = keys::generate(KeyKind::PostQuantum).unwrap();
        store.save_identity(&kp.identity, &secret("my passphrase".into()), false).unwrap();
        assert_eq!(seal_my_key(&store, "wrong".into()).unwrap_err().code, "wrongPassphrase");
        let (code, sealed) = seal_my_key(&store, "my passphrase".into()).unwrap();
        let id = load_import(&sealed, Some(code)).unwrap();
        assert_eq!(keys::recipient_of(&id).unwrap(), kp.recipient);
    }

    #[test]
    fn imports_transfers_with_the_code_typed_loosely() {
        let kp = keys::generate(KeyKind::PostQuantum).unwrap();
        let code = core::share::new_transfer_code().unwrap();
        let sealed = core::share::seal_transfer(&kp.identity, &code).unwrap();
        let loose = code.expose_secret().to_lowercase().replace('-', " ");
        let id = load_import(&sealed, Some(secret(loose))).unwrap();
        assert_eq!(keys::recipient_of(&id).unwrap(), kp.recipient);
        assert_eq!(load_import(&sealed, Some(secret("WRONG-CODE-0000".into()))).unwrap_err().code, "wrongPassphrase");
        assert_eq!(load_import(&sealed, None).unwrap_err().code, "wrongPassphrase");
        // A passphrase-protected key still opens with its passphrase as typed.
        let protected = keys::protect_identity(&kp.identity, &secret("correct horse".into())).unwrap();
        assert!(load_import(&protected, Some(secret("correct horse".into()))).is_ok());
    }

    #[test]
    fn reads_key_files_and_refuses_anything_else() {
        let dir = tempfile::tempdir().unwrap();
        let key = dir.path().join("key.txt");
        std::fs::write(&key, "# created: today\nAGE-SECRET-KEY-1ABC\n").unwrap();
        assert_eq!(read_key_text(&key).unwrap(), "# created: today\nAGE-SECRET-KEY-1ABC\n");

        let binary = dir.path().join("photo.jpg");
        std::fs::write(&binary, [0xff, 0xd8, 0xff, 0xe0, 0x00]).unwrap();
        assert_eq!(read_key_text(&binary).unwrap_err().code, "invalidKey");

        let big = dir.path().join("big.txt");
        std::fs::write(&big, vec![b'a'; KEY_FILE_MAX as usize + 1]).unwrap();
        assert_eq!(read_key_text(&big).unwrap_err().code, "invalidKey");

        assert_eq!(read_key_text(&dir.path().join("missing")).unwrap_err().code, "io");
    }
}

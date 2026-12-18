//! Android file bridge (D-025): talks to `LockboxPlugin.kt`. Android hands out content:// URIs,
//! so picked files are copied into a temporary folder in the app cache, the core works there on
//! plain paths, and results are copied out to wherever the person chooses.
//!
//! Layout of the temporary folder: `in/<n>/…` holds each pick (and each unlock's output, next to
//! its `.age` copy); `out/` holds locked files waiting to be saved. It is emptied at start-up and
//! job folders are removed when the UI is done with them (`discard`).

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::json;
use tauri::plugin::{Builder, PluginHandle, TauriPlugin};
use tauri::{Manager, Wry};

use crate::temp::job_of;
use crate::{CmdResult, UiError};

pub struct Bridge {
    handle: PluginHandle<Wry>,
    root: PathBuf,
    next: AtomicU64,
}

pub fn init() -> TauriPlugin<Wry> {
    Builder::new("lockbox-android")
        .setup(|app, api| {
            let handle = api.register_android_plugin("io.github.dansm5.lockbox", "LockboxPlugin")?;
            let root = app.path().app_cache_dir()?.join("lockbox-tmp");
            let _ = std::fs::remove_dir_all(&root);
            app.manage(Bridge { handle, root, next: AtomicU64::new(0) });
            Ok(())
        })
        .build()
}

#[derive(Deserialize, Default)]
struct Reply {
    #[serde(default)]
    paths: Vec<String>,
    saved: Option<String>,
}

fn io_err(path: &Path, e: std::io::Error) -> UiError {
    UiError::new("io", format!("{}: {e}", path.display()))
}

impl Bridge {
    fn call<T: DeserializeOwned>(&self, command: &str, args: serde_json::Value) -> CmdResult<T> {
        self.handle.run_mobile_plugin(command, args).map_err(|e| match e {
            tauri::plugin::mobile::PluginInvokeError::InvokeRejected(r) if r.code.as_deref() == Some("noSpace") => {
                UiError::new("noSpace", r.message.unwrap_or_default())
            }
            other => UiError::new("io", other.to_string()),
        })
    }

    /// A new, empty job folder for one pick.
    fn fresh_dir(&self) -> CmdResult<PathBuf> {
        let dir = self.root.join("in").join(self.next.fetch_add(1, Ordering::Relaxed).to_string());
        std::fs::create_dir_all(&dir).map_err(|e| io_err(&dir, e))?;
        Ok(dir)
    }

    /// Where locked files wait until they're saved.
    pub fn out_dir(&self) -> CmdResult<PathBuf> {
        let dir = self.root.join("out");
        std::fs::create_dir_all(&dir).map_err(|e| io_err(&dir, e))?;
        Ok(dir)
    }

    /// Files shared with Lockbox since the last call, copied into app storage.
    pub fn take_shared(&self) -> CmdResult<Vec<String>> {
        let dir = self.fresh_dir()?;
        let r: Reply = self.call("takeShared", json!({ "dir": dir }))?;
        if r.paths.is_empty() {
            let _ = std::fs::remove_dir(&dir);
        }
        Ok(r.paths)
    }

    pub fn print(&self, title: &str) -> CmdResult<()> {
        let _: serde_json::Value = self.call("print", json!({ "title": title }))?;
        Ok(())
    }

    pub fn share_text(&self, text: &str, title: &str) -> CmdResult<()> {
        let _: serde_json::Value = self.call("shareText", json!({ "text": text, "title": title }))?;
        Ok(())
    }

    pub fn qr_screen(&self, on: bool, secure: bool) -> CmdResult<()> {
        let _: serde_json::Value = self.call("qrScreen", json!({ "on": on, "secure": secure }))?;
        Ok(())
    }

    /// Scans with the camera; `hint` and `cancel` are the scan screen's texts.
    pub fn scan_camera(&self, hint: &str, cancel: &str) -> CmdResult<crate::CameraScan> {
        self.call("scanCamera", json!({ "hint": hint, "cancel": cancel }))
    }

    /// (cancelled, text): text is None when the picture has no QR code.
    pub fn scan_picture(&self) -> CmdResult<(bool, Option<String>)> {
        #[derive(serde::Deserialize, Default)]
        #[serde(default)]
        struct Scan {
            cancelled: bool,
            text: Option<String>,
        }
        let r: Scan = self.call("scanPicture", json!({}))?;
        Ok((r.cancelled, r.text))
    }

    /// Fingerprint, face or screen lock (D-038).
    pub fn confirm_owner(&self, title: &str, reason: &str) -> CmdResult<crate::owner::Owner> {
        #[derive(serde::Deserialize)]
        struct Reply {
            result: String,
        }
        let r: Reply = self.call("confirmOwner", json!({ "title": title, "reason": reason }))?;
        Ok(crate::owner::Owner::from_name(&r.result))
    }

    pub fn set_system_bars(&self, dark: bool) -> CmdResult<()> {
        let _: serde_json::Value = self.call("setSystemBars", json!({ "dark": dark }))?;
        Ok(())
    }

    pub fn pick_files(&self, multiple: bool) -> CmdResult<Vec<String>> {
        let dir = self.fresh_dir()?;
        let r: Reply = self.call("pickFiles", json!({ "dir": dir, "multiple": multiple }))?;
        Ok(r.paths)
    }

    pub fn pick_folder(&self) -> CmdResult<Vec<String>> {
        let dir = self.fresh_dir()?;
        let r: Reply = self.call("pickFolder", json!({ "dir": dir }))?;
        Ok(r.paths)
    }

    /// Lets the person save a copy of `path`; returns the name it was saved as, or None if cancelled.
    pub fn save_file(&self, path: &Path, name: &str) -> CmdResult<Option<String>> {
        let r: Reply = self.call("saveFile", json!({ "path": path, "name": name }))?;
        Ok(r.saved)
    }

    /// Copies the folder `path` into a new folder inside the one the person picks.
    pub fn export_folder(&self, path: &Path) -> CmdResult<Option<String>> {
        let r: Reply = self.call("exportFolder", json!({ "path": path }))?;
        Ok(r.saved)
    }

    /// Removes the job folders (or waiting files) that `paths` belong to. Paths outside the
    /// temporary folder are ignored.
    pub fn discard(&self, paths: &[String]) {
        for p in paths {
            if let Some(target) = job_of(&self.root, Path::new(p)) {
                let _ = if target.is_dir() { std::fs::remove_dir_all(&target) } else { std::fs::remove_file(&target) };
            }
        }
    }
}

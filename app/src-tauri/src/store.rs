//! What the app remembers between runs, in the app's config folder:
//!
//! - `identity.age` — this person's secret key, protected by their passphrase (D-005).
//! - `settings.json` — saved public keys (e.g. the family recovery key) and preferences.
//!
//! Nothing here is secret except `identity.age`, which is useless without the passphrase.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use lockbox_core::keys::{self, KeyKind};
use lockbox_core::{Error, ExposeSecret, Result, SecretString};
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

const IDENTITY_FILE: &str = "identity.age";
const SETTINGS_FILE: &str = "settings.json";

/// A saved public key.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Contact {
    pub label: String,
    pub key: String,
    /// Pre-selected for every new file (the family recovery key).
    pub always: bool,
}

/// Everything in `settings.json`. Unknown fields are ignored and missing ones take defaults, so
/// older and newer versions of the app can read each other's file.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub contacts: Vec<Contact>,
    /// The public key of `identity.age`, cached so it can be shown without the passphrase.
    pub my_public_key: Option<String>,
    /// UI preferences (language, theme, ...), declared and validated by the UI (D-021).
    pub preferences: BTreeMap<String, Value>,
    /// Before 0.2 the default compression was stored here; moved to `preferences`.
    #[serde(skip_serializing)]
    compression: Option<String>,
}

/// Limits for stored preferences, so a bug can't fill the settings file.
const MAX_PREFERENCE_KEY: usize = 64;
const MAX_PREFERENCE_VALUE: usize = 4096;

impl Settings {
    /// Moves settings from older layouts into the current one.
    fn migrate(mut self) -> Self {
        if let Some(c) = self.compression.take() {
            self.preferences.entry("compression".into()).or_insert(Value::String(c));
        }
        self
    }

    /// Stores a preference. `null` removes it (back to the default).
    pub fn set_preference(&mut self, key: &str, value: Value) -> Result<()> {
        let valid_key = !key.is_empty()
            && key.len() <= MAX_PREFERENCE_KEY
            && key.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_');
        if !valid_key {
            return Err(Error::InvalidInput(format!("bad preference name '{key}'")));
        }
        if value.is_null() {
            self.preferences.remove(key);
            return Ok(());
        }
        if value.to_string().len() > MAX_PREFERENCE_VALUE {
            return Err(Error::InvalidInput(format!("preference '{key}' is too large")));
        }
        self.preferences.insert(key.to_owned(), value);
        Ok(())
    }
}

pub struct Store {
    dir: PathBuf,
}

impl Store {
    pub fn new(dir: PathBuf) -> Self {
        Store { dir }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn identity_path(&self) -> PathBuf {
        self.dir.join(IDENTITY_FILE)
    }

    pub fn load(&self) -> Settings {
        fs::read_to_string(self.dir.join(SETTINGS_FILE))
            .ok()
            .and_then(|s| serde_json::from_str::<Settings>(&s).ok())
            .unwrap_or_default()
            .migrate()
    }

    pub fn save(&self, settings: &Settings) -> Result<()> {
        let json = serde_json::to_string_pretty(settings).expect("settings serialise");
        write_atomic(&self.dir.join(SETTINGS_FILE), json.as_bytes(), false)
    }

    pub fn has_identity(&self) -> bool {
        self.identity_path().is_file()
    }

    /// Stores a key, protected by `passphrase`. Refuses to replace an existing key unless asked:
    /// losing it would lock the person out of their files.
    pub fn save_identity(&self, identity: &SecretString, passphrase: &SecretString, replace: bool) -> Result<String> {
        if self.has_identity() && !replace {
            return Err(Error::OutputExists(self.identity_path()));
        }
        let recipient = keys::recipient_of(identity)?;
        if keys::recipient_kind(&recipient)? == KeyKind::Ssh {
            return Err(Error::InvalidKey("SSH keys can't be used as your own key".into()));
        }
        let protected = keys::protect_identity(identity, passphrase)?;
        write_atomic(&self.identity_path(), protected.as_bytes(), true)?;
        let mut s = self.load();
        s.my_public_key = Some(recipient.clone());
        self.save(&s)?;
        Ok(recipient)
    }

    /// Opens the stored key with its passphrase.
    pub fn unlock_identity(&self, passphrase: &SecretString) -> Result<SecretString> {
        let path = self.identity_path();
        let text = fs::read_to_string(&path).map_err(|e| Error::Io { path: Some(path), source: e })?;
        keys::load_identity(&text, Some(passphrase))
    }

    /// Changes the passphrase of the stored key.
    pub fn change_passphrase(&self, old: &SecretString, new: &SecretString) -> Result<()> {
        let id = self.unlock_identity(old)?;
        self.save_identity(&id, new, true).map(|_| ())
    }
}

/// Writes via a temporary file + rename so a crash never leaves a half-written key or settings
/// file. `private` restricts the file to its owner on Unix.
fn write_atomic(path: &Path, data: &[u8], private: bool) -> Result<()> {
    let dir = path.parent().expect("file has a parent folder");
    fs::create_dir_all(dir).map_err(|e| Error::Io { path: Some(dir.into()), source: e })?;
    let tmp = path.with_extension("tmp");
    let io = |e| Error::Io { path: Some(tmp.clone()), source: e };
    let mut opts = fs::OpenOptions::new();
    opts.write(true).create(true).truncate(true);
    #[cfg(unix)]
    if private {
        std::os::unix::fs::OpenOptionsExt::mode(&mut opts, 0o600);
    }
    #[cfg(not(unix))]
    let _ = private;
    let mut f = opts.open(&tmp).map_err(io)?;
    f.write_all(data).map_err(io)?;
    f.sync_all().map_err(io)?;
    drop(f);
    fs::rename(&tmp, path).map_err(|e| Error::Io { path: Some(path.into()), source: e })
}

/// Just the secret key line(s) of an identity file, without comments: what goes on the
/// printed backup. The ~2,000-character post-quantum public key is left out; `age-keygen -y`
/// recreates it.
pub fn secret_key_text(identity: &SecretString) -> Result<String> {
    keys::recipient_of(identity)?; // must be a valid key
    Ok(identity
        .expose_secret()
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .collect::<Vec<_>>()
        .join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(x: &str) -> SecretString {
        SecretString::from(x.to_owned())
    }

    #[test]
    fn settings_roundtrip_and_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path().join("cfg"));
        assert_eq!(store.load(), Settings::default());
        let mut settings = store.load();
        settings.contacts.push(Contact { label: "Family recovery".into(), key: "age1pq1xyz".into(), always: true });
        settings.set_preference("theme", Value::from("dark")).unwrap();
        store.save(&settings).unwrap();
        assert_eq!(store.load(), settings);
        // Unknown or missing fields fall back to defaults.
        fs::write(dir.path().join("cfg/settings.json"), r#"{"contacts": [], "future": 1}"#).unwrap();
        assert_eq!(store.load(), Settings::default());
    }

    #[test]
    fn old_compression_setting_is_migrated() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("settings.json"), r#"{"contacts": [], "compression": "xz"}"#).unwrap();
        let store = Store::new(dir.path().to_path_buf());
        let s = store.load();
        assert_eq!(s.preferences.get("compression"), Some(&Value::from("xz")));
        store.save(&s).unwrap();
        let saved: Value = serde_json::from_str(&fs::read_to_string(dir.path().join("settings.json")).unwrap()).unwrap();
        assert!(saved.get("compression").is_none(), "only the new location is written");
        assert_eq!(store.load().preferences.get("compression"), Some(&Value::from("xz")));
    }

    #[test]
    fn preferences_are_validated() {
        let mut s = Settings::default();
        s.set_preference("ui.language", Value::from("es")).unwrap();
        assert!(s.set_preference("", Value::from(1)).is_err());
        assert!(s.set_preference("bad key!", Value::from(1)).is_err());
        assert!(s.set_preference("big", Value::from("x".repeat(5000))).is_err());
        s.set_preference("ui.language", Value::Null).unwrap();
        assert!(s.preferences.is_empty());
    }

    #[test]
    fn identity_is_protected_and_not_replaced_by_accident() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path().to_path_buf());
        let pair = keys::generate(KeyKind::PostQuantum).unwrap();
        let public = store.save_identity(&pair.identity, &s("pw"), false).unwrap();
        assert_eq!(public, pair.recipient);
        assert_eq!(store.load().my_public_key.as_deref(), Some(public.as_str()));
        let on_disk = fs::read_to_string(store.identity_path()).unwrap();
        assert!(keys::is_protected(&on_disk));

        assert!(matches!(store.unlock_identity(&s("bad")), Err(Error::WrongPassphrase)));
        assert_eq!(store.unlock_identity(&s("pw")).unwrap().expose_secret(), pair.identity.expose_secret());

        let other = keys::generate(KeyKind::PostQuantum).unwrap();
        assert!(matches!(store.save_identity(&other.identity, &s("pw"), false), Err(Error::OutputExists(_))));

        store.change_passphrase(&s("pw"), &s("new")).unwrap();
        assert!(store.unlock_identity(&s("new")).is_ok());
        assert!(store.unlock_identity(&s("pw")).is_err());
    }

    #[test]
    fn secret_text_is_just_the_key() {
        let pair = keys::generate(KeyKind::PostQuantum).unwrap();
        let text = secret_key_text(&pair.identity).unwrap();
        assert!(text.starts_with("AGE-SECRET-KEY-PQ-1"));
        assert!(!text.contains('#') && !text.contains('\n'));
    }
}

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
use lockbox_core::{Compression, Error, ExposeSecret, Result, SecretString};
use serde::{Deserialize, Serialize};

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

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub contacts: Vec<Contact>,
    pub compression: String,
    /// The public key of `identity.age`, cached so it can be shown without the passphrase.
    pub my_public_key: Option<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { contacts: Vec::new(), compression: Compression::Gzip.name().into(), my_public_key: None }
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
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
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

/// The printable backup sheet: the secret key plus how to use it without Lockbox. The public
/// key is left out (about 2,000 characters for post-quantum keys); `age-keygen -y` recreates it.
pub fn backup_text(identity: &SecretString) -> Result<String> {
    keys::recipient_of(identity)?; // must be a valid key
    let secret: Vec<&str> = identity
        .expose_secret()
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .collect();
    Ok(format!(
        "LOCKBOX KEY BACKUP\n\
         Keep this paper somewhere safe. Anyone who has it can open your locked files.\n\n\
         SECRET KEY\n{}\n\n\
         TO USE IT IN LOCKBOX ON A NEW COMPUTER\n  \
         Keys > I already have a key > paste the secret key above.\n\n\
         TO OPEN A FILE WITHOUT LOCKBOX (needs age 1.3 or newer, and tar)\n  \
         1. Type the secret key into a file named key.txt\n  \
         2. age -d -i key.txt NAME.tar.gz.age | tar -xzf -\n     \
         (.tar.xz.age: tar -xJf -   .tar.zst.age: tar --zstd -xf -\n      \
         .tar.bz2.age: tar -xjf -   .tar.age: tar -xf -)\n  \
         Your public key, to share again: age-keygen -y key.txt\n",
        secret.join("\n")
    ))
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
        store.save(&settings).unwrap();
        assert_eq!(store.load(), settings);
        // Unknown or missing fields fall back to defaults.
        fs::write(dir.path().join("cfg/settings.json"), r#"{"contacts": []}"#).unwrap();
        assert_eq!(store.load().compression, "gzip");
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
    fn backup_mentions_key_and_commands() {
        let pair = keys::generate(KeyKind::PostQuantum).unwrap();
        let text = backup_text(&pair.identity).unwrap();
        assert!(!text.contains(&pair.recipient), "the long public key is left out");
        assert!(text.contains("AGE-SECRET-KEY-PQ-1"));
        assert!(text.contains("age -d -i key.txt"));
        assert!(!text.contains("# created"), "comment lines are left out");
    }
}

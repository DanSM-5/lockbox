//! Sharing keys by QR code (decisions D-034 to D-036): what goes into a QR code, what a scanned
//! one holds, and the one-time transfer that carries a private key to another device.
//!
//! A transfer is an armored age file, encrypted with a scrypt passphrase that is the transfer
//! code (`K7QM-2XRA-9PTF`), holding only the secret key line. `age -d` opens it with the code.

use std::io::Write;

use age::armor::{ArmoredWriter, Format};
use age::secrecy::{ExposeSecret, SecretString};

use crate::keys::{self, KeyKind};
use crate::{Error, Result};

/// Crockford's base32: no I, L, O or U, so codes are hard to misread.
const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
const CODE_GROUPS: usize = 3;
const GROUP_LEN: usize = 4;
const CODE_LEN: usize = CODE_GROUPS * GROUP_LEN;

/// scrypt cost for transfers: 2^15 (32 MiB, well under a second on old phones). The code is
/// random (60 bits), so the passphrase cost that protects human-chosen passphrases isn't needed,
/// and a desktop's calibrated cost could need more memory than an old phone has.
const TRANSFER_LOG_N: u8 = 15;

/// What a scanned QR code holds.
#[derive(Debug)]
pub enum Scanned {
    /// Someone's public key, normalised (age keys lowercased, D-036).
    PublicKey { recipient: String, kind: KeyKind },
    /// A private key transfer (D-035): needs the transfer code.
    Transfer(String),
    /// A plain secret key (for example from the backup sheet).
    SecretKey(SecretString),
    /// Not something Lockbox understands.
    Unknown,
}

/// Works out what a scanned QR code holds.
pub fn classify(text: &str) -> Scanned {
    let t = text.trim();
    if keys::is_protected(t) {
        return Scanned::Transfer(t.to_owned());
    }
    let lower = t.to_ascii_lowercase();
    if lower.starts_with("age-secret-key-") || t.lines().any(|l| l.trim().starts_with("AGE-SECRET-KEY-")) {
        let secret = SecretString::from(secret_text(t));
        return match keys::recipient_of(&secret) {
            Ok(_) => Scanned::SecretKey(secret),
            Err(_) => Scanned::Unknown,
        };
    }
    let candidate = if lower.starts_with("age1") { lower } else { t.to_owned() };
    match keys::recipient_kind(&candidate) {
        Ok(kind) => Scanned::PublicKey { recipient: candidate, kind },
        Err(_) => Scanned::Unknown,
    }
}

/// A secret key as scanned, with the line uppercased if the whole thing came lowercased.
fn secret_text(t: &str) -> String {
    if t.starts_with("age-secret-key-") { t.to_ascii_uppercase() } else { t.to_owned() }
}

/// The text to put in a QR code for a public key: age keys in capitals (QR alphanumeric mode,
/// much smaller), SSH keys as they are.
pub fn qr_text_for_recipient(recipient: &str) -> String {
    let r = recipient.trim();
    if r.starts_with("age1") { r.to_ascii_uppercase() } else { r.to_owned() }
}

/// Just the secret key line of an identity file, without comments: what goes in a transfer or
/// on the backup sheet's QR code.
pub fn secret_line(identity: &SecretString) -> Result<SecretString> {
    keys::recipient_of(identity)?;
    identity
        .expose_secret()
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| SecretString::from(l.to_owned()))
        .ok_or_else(|| Error::InvalidKey("no secret key found".into()))
}

/// A new random transfer code, `XXXX-XXXX-XXXX` (60 bits).
pub fn new_transfer_code() -> Result<SecretString> {
    let mut bits = getrandom::u64().map_err(|e| Error::from(std::io::Error::other(e.to_string())))?;
    let mut raw = String::with_capacity(CODE_LEN);
    for _ in 0..CODE_LEN {
        raw.push(ALPHABET[(bits & 31) as usize] as char);
        bits >>= 5;
    }
    Ok(SecretString::from(group(&raw)))
}

fn group(raw: &str) -> String {
    raw.as_bytes()
        .chunks(GROUP_LEN)
        .map(|c| std::str::from_utf8(c).expect("ASCII"))
        .collect::<Vec<_>>()
        .join("-")
}

/// The canonical form of a typed transfer code, or None if it can't be one. Case, spaces and
/// dashes don't matter, and O, I and L read as 0, 1 and 1.
pub fn normalize_code(input: &str) -> Option<SecretString> {
    let mut raw = String::with_capacity(CODE_LEN);
    for c in input.chars() {
        let c = match c.to_ascii_uppercase() {
            ' ' | '-' | '\t' => continue,
            'O' => '0',
            'I' | 'L' => '1',
            c => c,
        };
        if !ALPHABET.contains(&(c as u8)) || !c.is_ascii() {
            return None;
        }
        raw.push(c);
    }
    (raw.len() == CODE_LEN).then(|| SecretString::from(group(&raw)))
}

/// Seals a private key for transfer with a code from [`new_transfer_code`].
pub fn seal_transfer(identity: &SecretString, code: &SecretString) -> Result<String> {
    let secret = secret_line(identity)?;
    let mut recipient = age::scrypt::Recipient::new(code.clone());
    recipient.set_work_factor(TRANSFER_LOG_N);
    let encryptor = age::Encryptor::with_recipients(std::iter::once(&recipient as _))
        .map_err(|e| Error::InvalidInput(e.to_string()))?;
    let mut out = Vec::new();
    let armored = ArmoredWriter::wrap_output(&mut out, Format::AsciiArmor)?;
    let mut w = encryptor.wrap_output(armored)?;
    w.write_all(secret.expose_secret().as_bytes())?;
    w.write_all(b"\n")?;
    w.finish()?.finish()?;
    Ok(String::from_utf8(out).expect("armor is ASCII"))
}

/// Opens a transfer with the code as typed. A code that can't be one, or the wrong code, is
/// [`Error::WrongPassphrase`].
pub fn open_transfer(data: &str, typed_code: &str) -> Result<SecretString> {
    let code = normalize_code(typed_code).ok_or(Error::WrongPassphrase)?;
    keys::unprotect_identity(data, &code)
}

/// True if a scanned public key (as [`classify`] returns it) is `own`, your own public key.
pub fn is_own_key(own: &str, scanned: &str) -> bool {
    own.trim() == scanned.trim()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_public_keys_in_any_case() {
        for kind in [KeyKind::PostQuantum, KeyKind::Classic] {
            let kp = keys::generate(kind).unwrap();
            let qr = qr_text_for_recipient(&kp.recipient);
            assert_eq!(qr, kp.recipient.to_ascii_uppercase());
            match classify(&qr) {
                Scanned::PublicKey { recipient, kind: k } => {
                    assert_eq!(recipient, kp.recipient);
                    assert_eq!(k, kind);
                }
                other => panic!("{other:?}"),
            }
        }
    }

    #[test]
    fn classifies_ssh_keys_as_they_are() {
        let ssh = "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIHsKLqeplhpW+uObz5dvMgjz1OxfM/XXUB+VHtZ6isGN alice@example";
        assert_eq!(qr_text_for_recipient(ssh), ssh);
        assert!(matches!(classify(ssh), Scanned::PublicKey { kind: KeyKind::Ssh, .. }));
    }

    #[test]
    fn classifies_secret_keys_and_identity_files() {
        let kp = keys::generate(KeyKind::PostQuantum).unwrap();
        let line = secret_line(&kp.identity).unwrap();
        assert!(line.expose_secret().starts_with("AGE-SECRET-KEY-PQ-1"));
        assert!(!line.expose_secret().contains('#'));
        for text in [line.expose_secret().to_owned(), kp.identity.expose_secret().to_owned()] {
            match classify(&text) {
                Scanned::SecretKey(s) => assert_eq!(keys::recipient_of(&s).unwrap(), kp.recipient),
                other => panic!("{other:?}"),
            }
        }
        assert!(matches!(classify("AGE-SECRET-KEY-1NOTREAL"), Scanned::Unknown));
    }

    #[test]
    fn unknown_text_is_unknown() {
        for t in ["", "hello", "https://example.com", "age1notakey", "WIFI:S:home;;"] {
            assert!(matches!(classify(t), Scanned::Unknown), "{t}");
        }
    }

    #[test]
    fn codes_are_random_grouped_and_unambiguous() {
        let a = new_transfer_code().unwrap();
        let b = new_transfer_code().unwrap();
        assert_ne!(a.expose_secret(), b.expose_secret());
        let s = a.expose_secret();
        assert_eq!(s.len(), 14);
        assert_eq!(s.matches('-').count(), 2);
        assert!(s.chars().filter(|c| *c != '-').all(|c| ALPHABET.contains(&(c as u8))));
    }

    #[test]
    fn typed_codes_are_forgiving() {
        let want = "K7QM-2XRA-9PT1";
        for typed in ["K7QM-2XRA-9PT1", "k7qm 2xra 9ptl", "K7QM2XRA9PTI", " k7qm-2xra-9pt1 "] {
            assert_eq!(normalize_code(typed).unwrap().expose_secret(), want, "{typed}");
        }
        assert_eq!(normalize_code("0O00-0000-0000").unwrap().expose_secret(), "0000-0000-0000");
        for bad in ["", "K7QM-2XRA", "K7QM-2XRA-9PT1-X", "K7QM-2XRA-9PTU", "K7QM-2XRA-9PT!", "K7QM-2XRA-9PTé"] {
            assert!(normalize_code(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn transfer_roundtrip_and_wrong_codes() {
        let kp = keys::generate(KeyKind::PostQuantum).unwrap();
        let code = new_transfer_code().unwrap();
        let sealed = seal_transfer(&kp.identity, &code).unwrap();
        assert!(sealed.starts_with("-----BEGIN AGE ENCRYPTED FILE-----"));
        assert!(sealed.len() < 700, "transfer is {} bytes", sealed.len());
        assert!(matches!(classify(&sealed), Scanned::Transfer(_)));

        let typed = code.expose_secret().to_lowercase().replace('-', " ");
        let opened = open_transfer(&sealed, &typed).unwrap();
        assert_eq!(keys::recipient_of(&opened).unwrap(), kp.recipient);

        let other = new_transfer_code().unwrap();
        assert!(matches!(open_transfer(&sealed, other.expose_secret()), Err(Error::WrongPassphrase)));
        assert!(matches!(open_transfer(&sealed, "nope"), Err(Error::WrongPassphrase)));
    }

    #[test]
    fn recognises_your_own_key() {
        let kp = keys::generate(KeyKind::PostQuantum).unwrap();
        let other = keys::generate(KeyKind::PostQuantum).unwrap();
        assert!(is_own_key(&kp.recipient, &kp.recipient));
        assert!(!is_own_key(&kp.recipient, &other.recipient));
    }
}

//! The age protocol (<https://age-encryption.org/v1>), via the `age` crate.

use std::io::{self, BufRead, Read};
use std::str::FromStr;

use age::armor::{ArmoredReader, ArmoredWriter, Format};
use age::secrecy::ExposeSecret;
use age::stream::StreamWriter;
use age::{DecryptError, EncryptError};

use super::{Cipher, DecryptKey, EncryptKey, KeyRequirement, Protocol};
use crate::stream::FinishWrite;
use crate::{Error, Result};

pub struct AgeCipher;

impl AgeCipher {
    pub(crate) fn sniff_str(&self, s: &str) -> bool {
        Cipher::sniff(self, s.as_bytes())
    }
}

const BINARY_MAGIC: &[u8] = b"age-encryption.org/v1\n";
const ARMOR_MAGIC: &[u8] = b"-----BEGIN AGE ENCRYPTED FILE-----";

type AgeWriter<'a> = StreamWriter<ArmoredWriter<Box<dyn FinishWrite + 'a>>>;

impl FinishWrite for AgeWriter<'_> {
    fn finish(self: Box<Self>) -> io::Result<()> {
        (*self).finish()?.finish()?.finish()
    }
}

impl Cipher for AgeCipher {
    fn protocol(&self) -> Protocol {
        Protocol::Age
    }

    fn extension(&self) -> &'static str {
        "age"
    }

    fn sniff(&self, header: &[u8]) -> bool {
        let trimmed = trim_leading_whitespace(header);
        header.starts_with(BINARY_MAGIC) || trimmed.starts_with(ARMOR_MAGIC)
    }

    fn requirement(&self, input: Box<dyn BufRead + '_>) -> Result<KeyRequirement> {
        let decryptor = age::Decryptor::new_buffered(ArmoredReader::new(input)).map_err(map_decrypt)?;
        Ok(if decryptor.is_scrypt() { KeyRequirement::Passphrase } else { KeyRequirement::Identity })
    }

    fn encrypt<'a>(
        &self,
        key: &EncryptKey,
        armor: bool,
        out: Box<dyn FinishWrite + 'a>,
    ) -> Result<Box<dyn FinishWrite + 'a>> {
        let encryptor = match key {
            EncryptKey::Passphrase(p) => {
                if p.expose_secret().is_empty() {
                    return Err(Error::InvalidInput("the passphrase is empty".into()));
                }
                age::Encryptor::with_user_passphrase(p.clone())
            }
            EncryptKey::Recipients(list) => {
                if list.is_empty() {
                    return Err(Error::InvalidInput("no recipients".into()));
                }
                let parsed = list
                    .iter()
                    .map(|r| parse_recipient(r))
                    .collect::<Result<Vec<_>>>()?;
                age::Encryptor::with_recipients(parsed.iter().map(|r| r.as_ref() as _))
                    .map_err(map_encrypt)?
            }
        };
        let format = if armor { Format::AsciiArmor } else { Format::Binary };
        let armored = ArmoredWriter::wrap_output(out, format)?;
        Ok(Box::new(encryptor.wrap_output(armored)?))
    }

    fn decrypt<'a>(&self, key: &DecryptKey, input: Box<dyn BufRead + 'a>) -> Result<Box<dyn Read + 'a>> {
        let decryptor = age::Decryptor::new_buffered(ArmoredReader::new(input)).map_err(map_decrypt)?;
        let scrypt = decryptor.is_scrypt();
        let reader = match key {
            DecryptKey::Passphrase(p) => {
                if !scrypt {
                    return Err(Error::InvalidInput(
                        "this file is opened with a key, not a passphrase".into(),
                    ));
                }
                let identity = age::scrypt::Identity::new(p.clone());
                decryptor.decrypt(std::iter::once(&identity as _))
            }
            DecryptKey::Identities(files) => {
                if scrypt {
                    return Err(Error::InvalidInput(
                        "this file is opened with a passphrase, not a key".into(),
                    ));
                }
                let identities = parse_identities(files)?;
                decryptor.decrypt(identities.iter().map(|i| i.as_ref() as _))
            }
        };
        reader.map(|r| Box::new(r) as Box<dyn Read>).map_err(|e| match e {
            DecryptError::DecryptionFailed | DecryptError::NoMatchingKeys if scrypt => {
                Error::WrongPassphrase
            }
            other => map_decrypt(other),
        })
    }
}

fn trim_leading_whitespace(b: &[u8]) -> &[u8] {
    let start = b.iter().position(|c| !c.is_ascii_whitespace()).unwrap_or(b.len());
    &b[start..]
}

/// Parses any recipient age understands: post-quantum, X25519 or SSH public keys.
/// Classic and SSH keys are deprecated by `age` but still supported for compatibility (D-012).
#[allow(deprecated)]
pub(crate) fn parse_recipient(s: &str) -> Result<Box<dyn age::Recipient + Send>> {
    let s = s.trim();
    if let Ok(r) = age::pq::Recipient::from_str(s) {
        return Ok(Box::new(r));
    }
    if let Ok(r) = age::x25519::Recipient::from_str(s) {
        return Ok(Box::new(r));
    }
    if let Ok(r) = age::ssh::Recipient::from_str(s) {
        return Ok(Box::new(r));
    }
    Err(Error::InvalidKey(format!("not a public key: {}", abbreviate(s))))
}

pub(crate) fn parse_identities(
    files: &[age::secrecy::SecretString],
) -> Result<Vec<Box<dyn age::Identity + Send + Sync>>> {
    let mut all = Vec::new();
    for f in files {
        let file = age::IdentityFile::from_buffer(f.expose_secret().as_bytes())
            .map_err(|_| Error::InvalidKey("unreadable secret key file".into()))?;
        all.extend(file.into_identities().map_err(map_decrypt)?);
    }
    if all.is_empty() {
        return Err(Error::InvalidKey("no secret key found".into()));
    }
    Ok(all)
}

pub(crate) fn abbreviate(s: &str) -> String {
    if s.chars().count() > 24 { format!("{}…", s.chars().take(20).collect::<String>()) } else { s.into() }
}

fn map_encrypt(e: EncryptError) -> Error {
    match e {
        EncryptError::IncompatibleRecipients { .. } => Error::InvalidKey(
            "post-quantum and classic keys can't be used together in one file".into(),
        ),
        EncryptError::Io(e) => e.into(),
        other => Error::InvalidKey(other.to_string()),
    }
}

pub(crate) fn map_decrypt(e: DecryptError) -> Error {
    match e {
        DecryptError::NoMatchingKeys => Error::WrongKey,
        DecryptError::KeyDecryptionFailed => Error::WrongPassphrase,
        DecryptError::InvalidHeader | DecryptError::UnknownFormat => Error::NotEncrypted,
        DecryptError::Io(e) if e.kind() == io::ErrorKind::UnexpectedEof => {
            Error::Corrupt("the file is truncated".into())
        }
        DecryptError::Io(e) => e.into(),
        other => Error::Corrupt(other.to_string()),
    }
}

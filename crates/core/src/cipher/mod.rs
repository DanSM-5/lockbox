//! Encryption protocols. Each protocol is an adapter behind the [`Cipher`] trait, so adding
//! OpenPGP later means adding one module here (decision D-002).

use std::io::{BufRead, Read};

use age::secrecy::SecretString;

use crate::Result;
use crate::stream::FinishWrite;

pub mod age_cipher;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Protocol {
    Age,
}

impl Protocol {
    pub fn name(self) -> &'static str {
        match self {
            Protocol::Age => "age",
        }
    }
}

/// Who can open a file being locked.
pub enum EncryptKey {
    /// Public keys (age recipients, SSH public keys). Every one of them can open the file.
    Recipients(Vec<String>),
    /// A passphrase; only someone who knows it can open the file.
    Passphrase(SecretString),
}

/// What is used to open a locked file.
pub enum DecryptKey {
    /// Contents of one or more identity (secret key) files, already unprotected.
    Identities(Vec<SecretString>),
    Passphrase(SecretString),
}

/// What a locked file needs in order to be opened.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyRequirement {
    /// A secret key matching one of the file's recipients.
    Identity,
    Passphrase,
}

pub trait Cipher: Sync {
    fn protocol(&self) -> Protocol;
    /// File-name extension of the encrypted layer, without a dot.
    fn extension(&self) -> &'static str;
    /// True if `header` (the first bytes of a file) looks like this protocol.
    fn sniff(&self, header: &[u8]) -> bool;
    /// Reads just enough of `input` to tell what is needed to open it.
    fn requirement(&self, input: Box<dyn BufRead + '_>) -> Result<KeyRequirement>;
    fn encrypt<'a>(
        &self,
        key: &EncryptKey,
        armor: bool,
        out: Box<dyn FinishWrite + 'a>,
    ) -> Result<Box<dyn FinishWrite + 'a>>;
    fn decrypt<'a>(&self, key: &DecryptKey, input: Box<dyn BufRead + 'a>) -> Result<Box<dyn Read + 'a>>;
}

/// All supported protocols.
pub fn ciphers() -> [&'static dyn Cipher; 1] {
    [&age_cipher::AgeCipher]
}

pub fn cipher_for(protocol: Protocol) -> &'static dyn Cipher {
    match protocol {
        Protocol::Age => &age_cipher::AgeCipher,
    }
}

/// Finds the protocol of a file from its first bytes.
pub fn detect(header: &[u8]) -> Option<&'static dyn Cipher> {
    ciphers().into_iter().find(|c| c.sniff(header))
}

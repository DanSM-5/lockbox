//! `lockbox`: the command-line face of lockbox-core, for testing and power users.
//!
//! Argument parsing is hand-written to avoid dependencies (D-010).

use std::fs;
use std::io::{IsTerminal, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use lockbox_core::keys::{self, KeyKind};
use lockbox_core::*;

const USAGE: &str = "\
lockbox — put files and folders into one encrypted file, and get them back

USAGE:
  lockbox lock   [-r PUBKEY]... [-R FILE]... [-p] [-c COMP] [-l LEVEL] [-a] [-o OUTPUT] INPUT...
  lockbox unlock [-i KEYFILE]... [-p] [-C FOLDER] [--here] FILE
  lockbox list   [-i KEYFILE]... [-p] FILE
  lockbox inspect FILE
  lockbox keygen [--classic] [--protect] [-o KEYFILE]
  lockbox pubkey KEYFILE

OPTIONS:
  -r, --recipient PUBKEY   Who can open the file (age1pq1…, age1…, ssh-…). Repeatable.
  -R, --recipients-file F  Read public keys from a file, one per line. Repeatable.
  -p, --passphrase         Use a passphrase instead of keys.
  -c, --compression COMP   gzip (default), xz, zstd, bzip2 or none.
  -l, --level N            Compression level.
  -a, --armor              Write a text (ASCII-armored) file.
  -o, --output PATH        Output file (lock) or key file (keygen).
  -i, --identity KEYFILE   Secret key file. Repeatable.
  -C, --directory FOLDER   Where to unlock (default: current folder).
      --here               Unlock directly into FOLDER instead of a new subfolder.
      --classic            Generate a classic X25519 key instead of post-quantum.
      --protect            Protect the generated key file with a passphrase.

PASSPHRASES are read from LOCKBOX_PASSPHRASE (files) and LOCKBOX_KEY_PASSPHRASE (protected
key files), or from the first line of the files named by LOCKBOX_PASSPHRASE_FILE and
LOCKBOX_KEY_PASSPHRASE_FILE.

Files are named NAME.tar[.gz|.xz|.zst|.bz2].age and also open with the standard tools:
  age -d -i key.txt NAME.tar.gz.age | tar -xzf -
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(CliError::Usage(m)) => {
            eprintln!("lockbox: {m}\n\nRun `lockbox --help` for usage.");
            ExitCode::from(64)
        }
        Err(CliError::Core(e)) => {
            eprintln!("lockbox: {e}");
            ExitCode::from(e.code() as u8)
        }
    }
}

#[derive(Debug)]
enum CliError {
    Usage(String),
    Core(Error),
}

impl From<Error> for CliError {
    fn from(e: Error) -> Self {
        CliError::Core(e)
    }
}

type CliResult<T = ()> = Result<T, CliError>;

fn usage<T>(m: impl Into<String>) -> CliResult<T> {
    Err(CliError::Usage(m.into()))
}

/// Parsed flags and positional arguments.
#[derive(Default)]
struct Args {
    recipients: Vec<String>,
    recipient_files: Vec<PathBuf>,
    identities: Vec<PathBuf>,
    passphrase: bool,
    compression: Option<String>,
    level: Option<u32>,
    armor: bool,
    output: Option<PathBuf>,
    directory: Option<PathBuf>,
    here: bool,
    classic: bool,
    protect: bool,
    positional: Vec<String>,
}

fn parse(args: &[String]) -> CliResult<Args> {
    let mut a = Args::default();
    let mut it = args.iter();
    let mut only_positional = false;
    while let Some(arg) = it.next() {
        if only_positional || !arg.starts_with('-') || arg == "-" {
            a.positional.push(arg.clone());
            continue;
        }
        let mut value = |name: &str| -> CliResult<String> {
            match it.next() {
                Some(v) => Ok(v.clone()),
                None => usage(format!("{name} needs a value")),
            }
        };
        match arg.as_str() {
            "--" => only_positional = true,
            "-r" | "--recipient" => a.recipients.push(value(arg)?),
            "-R" | "--recipients-file" => a.recipient_files.push(value(arg)?.into()),
            "-i" | "--identity" => a.identities.push(value(arg)?.into()),
            "-p" | "--passphrase" => a.passphrase = true,
            "-c" | "--compression" => a.compression = Some(value(arg)?),
            "-l" | "--level" => {
                let v = value(arg)?;
                a.level = Some(v.parse().map_err(|_| CliError::Usage(format!("bad level '{v}'")))?);
            }
            "-a" | "--armor" => a.armor = true,
            "-o" | "--output" => a.output = Some(value(arg)?.into()),
            "-C" | "--directory" => a.directory = Some(value(arg)?.into()),
            "--here" => a.here = true,
            "--classic" => a.classic = true,
            "--protect" => a.protect = true,
            other => return usage(format!("unknown option '{other}'")),
        }
    }
    Ok(a)
}

fn run(args: &[String]) -> CliResult {
    let Some((cmd, rest)) = args.split_first() else {
        print!("{USAGE}");
        return Ok(());
    };
    match cmd.as_str() {
        "-h" | "--help" | "help" => {
            print!("{USAGE}");
            Ok(())
        }
        "-V" | "--version" => {
            println!("lockbox {VERSION}");
            Ok(())
        }
        "lock" => cmd_lock(parse(rest)?),
        "unlock" => cmd_unlock(parse(rest)?),
        "list" => cmd_list(parse(rest)?),
        "inspect" => cmd_inspect(parse(rest)?),
        "keygen" => cmd_keygen(parse(rest)?),
        "pubkey" => cmd_pubkey(parse(rest)?),
        other => usage(format!("unknown command '{other}'")),
    }
}

fn secret_from_env(var: &str) -> CliResult<Option<SecretString>> {
    if let Ok(v) = std::env::var(var) {
        return Ok(Some(SecretString::from(v)));
    }
    if let Ok(path) = std::env::var(format!("{var}_FILE")) {
        let text = fs::read_to_string(&path).map_err(|e| Error::Io { path: Some(path.into()), source: e })?;
        let line = text.lines().next().unwrap_or("").to_owned();
        return Ok(Some(SecretString::from(line)));
    }
    Ok(None)
}

fn passphrase() -> CliResult<SecretString> {
    match secret_from_env("LOCKBOX_PASSPHRASE")? {
        Some(p) => Ok(p),
        None => usage("--passphrase needs LOCKBOX_PASSPHRASE or LOCKBOX_PASSPHRASE_FILE to be set"),
    }
}

fn read(path: &PathBuf) -> CliResult<String> {
    Ok(fs::read_to_string(path).map_err(|e| Error::Io { path: Some(path.clone()), source: e })?)
}

fn decrypt_key(a: &Args) -> CliResult<DecryptKey> {
    if a.passphrase {
        return Ok(DecryptKey::Passphrase(passphrase()?));
    }
    if a.identities.is_empty() {
        return usage("give a key file with -i, or -p for a passphrase");
    }
    let key_pass = secret_from_env("LOCKBOX_KEY_PASSPHRASE")?;
    let ids = a
        .identities
        .iter()
        .map(|p| Ok(keys::load_identity(&read(p)?, key_pass.as_ref())?))
        .collect::<CliResult<Vec<_>>>()?;
    Ok(DecryptKey::Identities(ids))
}

fn single_file(a: &Args) -> CliResult<PathBuf> {
    match a.positional.as_slice() {
        [f] => Ok(f.into()),
        [] => usage("which file?"),
        _ => usage("give exactly one file"),
    }
}

/// Prints a progress line on stderr when it is a terminal.
struct Bar {
    enabled: bool,
}

impl Observer for Bar {
    fn progress(&self, p: &Progress) {
        if self.enabled && p.total > 0 {
            let pct = p.done.saturating_mul(100) / p.total;
            let name: String = p.current.chars().take(50).collect();
            eprint!("\r\x1b[2K{pct:3}%  {name}");
            let _ = std::io::stderr().flush();
        }
    }
}

impl Drop for Bar {
    fn drop(&mut self) {
        if self.enabled {
            eprint!("\r\x1b[2K");
        }
    }
}

fn bar() -> Bar {
    Bar { enabled: std::io::stderr().is_terminal() }
}

fn cmd_lock(a: Args) -> CliResult {
    if a.positional.is_empty() {
        return usage("what should be locked?");
    }
    let inputs: Vec<PathBuf> = a.positional.iter().map(PathBuf::from).collect();
    let compression: Compression = match &a.compression {
        Some(c) => c.parse().map_err(CliError::Usage)?,
        None => Compression::Gzip,
    };
    let key = if a.passphrase {
        if !a.recipients.is_empty() || !a.recipient_files.is_empty() {
            return usage("use either a passphrase or recipients, not both");
        }
        EncryptKey::Passphrase(passphrase()?)
    } else {
        let mut recipients = a.recipients.clone();
        for f in &a.recipient_files {
            recipients.extend(
                read(f)?.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).map(String::from),
            );
        }
        if recipients.is_empty() {
            return usage("give at least one recipient with -r/-R, or -p for a passphrase");
        }
        EncryptKey::Recipients(recipients)
    };
    let output = match a.output {
        Some(o) => o,
        None => PathBuf::from(naming::locked_file_name(&naming::suggest_base_name(&inputs), compression, "age")),
    };
    let mut opts = LockOptions::new(inputs, output, key);
    opts.compression = compression;
    opts.level = a.level;
    opts.armor = a.armor;
    let s = lock(&opts, &bar())?;
    println!("{}", s.output.display());
    eprintln!("locked {} files ({} → {} bytes)", s.files, s.bytes_in, s.bytes_out);
    Ok(())
}

fn cmd_unlock(a: Args) -> CliResult {
    let file = single_file(&a)?;
    let mut opts = UnlockOptions::new(file, a.directory.clone().unwrap_or_else(|| ".".into()), decrypt_key(&a)?);
    opts.into_subfolder = !a.here;
    let s = unlock(&opts, &bar())?;
    for w in &s.report.warnings {
        eprintln!("warning: {w}");
    }
    for item in &s.items {
        println!("{}", item.display());
    }
    Ok(())
}

fn cmd_list(a: Args) -> CliResult {
    let file = single_file(&a)?;
    for e in list(&file, &decrypt_key(&a)?, &bar())? {
        match e.kind {
            EntryKind::Dir => println!("{:>12}  {}/", "", e.path),
            EntryKind::Symlink => println!("{:>12}  {} (link)", "", e.path),
            _ => println!("{:>12}  {}", e.size, e.path),
        }
    }
    Ok(())
}

fn cmd_inspect(a: Args) -> CliResult {
    let i = inspect(&single_file(&a)?)?;
    let needs = match i.requirement {
        KeyRequirement::Identity => "a secret key",
        KeyRequirement::Passphrase => "a passphrase",
    };
    println!("format: {}\nopens with: {needs}\nsize: {} bytes", i.protocol.name(), i.size);
    Ok(())
}

fn cmd_keygen(a: Args) -> CliResult {
    let pair = keys::generate(if a.classic { KeyKind::Classic } else { KeyKind::PostQuantum })?;
    let text = if a.protect {
        let Some(p) = secret_from_env("LOCKBOX_KEY_PASSPHRASE")? else {
            return usage("--protect needs LOCKBOX_KEY_PASSPHRASE or LOCKBOX_KEY_PASSPHRASE_FILE to be set");
        };
        keys::protect_identity(&pair.identity, &p)?
    } else {
        pair.identity.expose_secret().to_owned()
    };
    match &a.output {
        Some(path) => {
            if path.exists() {
                return Err(Error::OutputExists(path.clone()).into());
            }
            write_private(path, &text)?;
            eprintln!("Public key: {}", pair.recipient);
        }
        None => print!("{text}"),
    }
    Ok(())
}

fn cmd_pubkey(a: Args) -> CliResult {
    let key_pass = secret_from_env("LOCKBOX_KEY_PASSPHRASE")?;
    let id = keys::load_identity(&read(&single_file(&a)?)?, key_pass.as_ref())?;
    println!("{}", keys::recipient_of(&id)?);
    Ok(())
}

/// Writes a secret file readable only by the owner (on Unix).
fn write_private(path: &PathBuf, text: &str) -> CliResult {
    let mut opts = fs::OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut opts, 0o600);
    let mut f = opts.open(path).map_err(|e| Error::Io { path: Some(path.clone()), source: e })?;
    f.write_all(text.as_bytes()).map_err(|e| Error::Io { path: Some(path.clone()), source: e })?;
    Ok(())
}

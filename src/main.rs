#![warn(unused_extern_crates)]
#![allow(special_module_name)]
use std::io::{stdin, IsTerminal, Read, Write};
use std::path::{Path, PathBuf};

use crate::lib::AnyhowResult;
use anyhow::{bail, Context};
use clap::{crate_version, Args, Parser};
use dialoguer::Password;
use k256::SecretKey;
use lib::AuthInfo;
use pkcs8::DecodePrivateKey;
use ring::signature::Ed25519KeyPair;
use sec1::pem::PemLabel;

mod commands;
mod lib;

/// Ledger & Governance ToolKit for cold wallets.
#[derive(Parser)]
#[command(name("quill"), version = crate_version!(), help_expected = true)]
pub struct CliOpts {
    #[command(flatten, next_help_heading = "COMMON")]
    global_opts: GlobalOpts,
    #[command(subcommand)]
    command: commands::Command,
}

const AUTH_FLAGS: &[&str] = &[
    "pem_file",
    "password_file",
    "hsm",
    "hsm_libpath",
    "hsm_slot",
    "hsm_id",
    "ledger",
];

#[derive(Args)]
struct GlobalOpts {
    /// Path to your PEM file (use "-" for STDIN)
    #[arg(long, global = true)]
    pem_file: Option<PathBuf>,

    /// If the PEM file is encrypted, read the password from this file (use "-" for STDIN)
    #[arg(long, global = true, requires = "pem_file")]
    password_file: Option<PathBuf>,

    /// Use a hardware key to sign messages.
    #[cfg_attr(not(feature = "hsm"), arg(hide = true))]
    #[arg(long, global = true)]
    hsm: bool,

    /// Path to the PKCS#11 module to use.
    #[cfg_attr(not(feature = "hsm"), arg(hide = true))]
    #[cfg_attr(
        target_os = "windows",
        doc = r"Defaults to C:\Program Files\OpenSC Project\OpenSC\pkcs11\opensc-pkcs11.dll"
    )]
    #[cfg_attr(
        target_os = "macos",
        doc = "Defaults to /Library/OpenSC/lib/pkcs11/opensc-pkcs11.so"
    )]
    #[cfg_attr(
        target_os = "linux",
        doc = "Defaults to /usr/lib/x86_64-linux-gnu/opensc-pkcs11.so"
    )]
    #[arg(long, global = true)]
    hsm_libpath: Option<PathBuf>,

    /// The slot that the hardware key is in. If OpenSC is installed, `pkcs11-tool --list-slots`
    #[cfg_attr(not(feature = "hsm"), arg(hide = true))]
    #[arg(long, global = true)]
    hsm_slot: Option<usize>,

    /// The ID of the key to use. Consult your hardware key's documentation.
    #[cfg_attr(not(feature = "hsm"), arg(hide = true))]
    #[arg(long, global = true)]
    hsm_id: Option<String>,

    /// No longer supported, included for compatibility
    #[arg(long, hide = true)]
    seed_file: Option<PathBuf>,

    /// Authenticate using a Ledger hardware wallet.
    #[cfg_attr(not(feature = "ledger"), arg(hide = true))]
    #[arg(long, global = true)]
    ledger: bool,

    /// Output the result(s) as UTF-8 QR codes.
    #[arg(long, global = true)]
    qr: bool,

    /// Fetches the root key before making requests so that interfacing with local instances is possible.
    /// DO NOT USE WITH ANY REAL INFORMATION
    #[arg(
        long = "insecure-local-dev-mode",
        name = "insecure-local-dev-mode",
        global = true
    )]
    fetch_root_key: bool,
}

fn main() {
    // Errors can carry text chosen by a canister (e.g. a reject message), so they are
    // escaped like any other third-party text before reaching the terminal. Otherwise
    // this matches the default `Termination` output for an `Err` returned from `main`.
    if let Err(e) = run() {
        eprintln!(
            "Error: {}",
            lib::format::escape_terminal_text(&format!("{e:?}"))
        );
        std::process::exit(1);
    }
}

fn run() -> AnyhowResult {
    let opts = CliOpts::parse();
    let qr = opts.global_opts.qr;
    let fetch_root_key = opts.global_opts.fetch_root_key;
    let auth = if let commands::Command::Generate(_) = &opts.command {
        AuthInfo::NoAuth
    } else {
        get_auth(opts.global_opts)?
    };
    commands::dispatch(&auth, opts.command, fetch_root_key, qr)?;
    Ok(())
}

fn get_auth(opts: GlobalOpts) -> AnyhowResult<AuthInfo> {
    if opts.seed_file.is_some() {
        bail!("Seed phrases are not accepted by commands directly anymore. Use `quill generate --phrase`.");
    } else if opts.hsm
        || opts.hsm_libpath.is_some()
        || opts.hsm_slot.is_some()
        || opts.hsm_id.is_some()
    {
        #[cfg(feature = "hsm")]
        {
            anyhow::ensure!(!opts.ledger, "Ledger flags cannot be used with HSM flags");
            anyhow::ensure!(
                opts.pem_file.is_none() && opts.password_file.is_none(),
                "PEM file flags cannot be used with HSM flags"
            );
            let mut hsm = lib::HSMInfo::new()?;
            if let Some(path) = opts.hsm_libpath {
                hsm.libpath = path;
            }
            if let Some(slot) = opts.hsm_slot {
                hsm.slot = slot;
            }
            if let Some(id) = opts.hsm_id {
                hsm.ident = id;
            }
            Ok(AuthInfo::Pkcs11Hsm(hsm))
        }
        #[cfg(not(feature = "hsm"))]
        {
            anyhow::bail!("This build of quill does not support HSM functionality.")
        }
    } else if opts.ledger {
        #[cfg(feature = "ledger")]
        {
            anyhow::ensure!(
                opts.pem_file.is_none() && opts.password_file.is_none(),
                "PEM file flags cannot be used with Ledger flags"
            );
            Ok(AuthInfo::Ledger)
        }
        #[cfg(not(feature = "ledger"))]
        {
            anyhow::bail!("This build of quill does not support Ledger functionality.")
        }
    } else if opts.pem_file.is_some() {
        pem_auth(opts)
    } else {
        Ok(AuthInfo::NoAuth)
    }
}

fn pem_auth(opts: GlobalOpts) -> AnyhowResult<AuthInfo> {
    let file = opts
        .pem_file
        .as_ref()
        .expect("pem_file needed for pem_auth");
    let pem = pem::parse_many(read_file(file, "PEM")?)?;
    for document in pem {
        match document.tag() {
            sec1::EcPrivateKey::PEM_LABEL => {
                return Ok(AuthInfo::K256Key(
                    SecretKey::from_sec1_der(document.contents()).with_context(|| {
                        format!("File {} was not a valid secp256k1 key", file.display())
                    })?,
                ))
            }
            "PRIVATE KEY" => {
                Ed25519KeyPair::from_pkcs8_maybe_unchecked(document.contents()).with_context(
                    || format!("File {} was not a valid Ed25519 key", file.display()),
                )?;
                return Ok(AuthInfo::Ed25519Key(document.into_contents()));
            }
            pkcs8::EncryptedPrivateKeyInfo::PEM_LABEL => {
                let password = if let Some(password_file) = &opts.password_file {
                    read_file(password_file, "password")?
                } else if stdin().is_terminal() {
                    Password::new()
                        .with_prompt("PEM decryption password")
                        .interact()?
                } else {
                    bail!("Must use --password-file if PEM file is encrypted and stdin cannot receive terminal input.");
                };
                return Ok(AuthInfo::K256Key(
                    SecretKey::from_pkcs8_encrypted_der(document.contents(), password)
                        .with_context(|| {
                            format!("Could not read file {} as a secp256k1 key", file.display())
                        })?,
                ));
            }
            _ => {}
        }
    }
    bail!(
        "File {} contained no recognized key formats",
        file.display()
    );
}

fn read_file(path: impl AsRef<Path>, name: &str) -> AnyhowResult<String> {
    let path = path.as_ref();
    if path == Path::new("-") {
        // read from STDIN
        let mut buffer = String::new();
        std::io::stdin()
            .read_to_string(&mut buffer)
            .map(|_| buffer)
            .context(format!("Couldn't read {name} from STDIN"))
    } else {
        std::fs::read_to_string(path).with_context(|| format!("Couldn't read {name} file"))
    }
}

fn write_file(path: impl AsRef<Path>, name: &str, content: &[u8]) -> AnyhowResult {
    let path = path.as_ref();
    if path == Path::new("-") {
        // write to STDOUT
        std::io::stdout()
            .lock()
            .write_all(content)
            .context("Couldn't write {name} to STDOUT")
    } else {
        write_secret_file(path, name, content, true)
    }
}

/// Checks that `path` is a valid destination for [`write_secret_file`], without touching it.
///
/// Symbolic links are always rejected, whether or not their target exists. If `overwrite` is
/// not set, any existing entry is rejected; otherwise only a regular file may be replaced.
fn check_secret_path(path: &Path, name: &str, overwrite: bool) -> AnyhowResult {
    match std::fs::symlink_metadata(path) {
        Ok(meta) if meta.file_type().is_symlink() => bail!(
            "{name} file {} is a symbolic link; refusing to write through it.",
            path.display()
        ),
        Ok(_) if !overwrite => bail!(
            "{name} file {} exists and overwrite is not set.",
            path.display()
        ),
        Ok(meta) if !meta.is_file() => {
            bail!("{name} file {} is not a regular file.", path.display())
        }
        Ok(_) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e).with_context(|| format!("Couldn't access {name} file")),
    }
}

/// Exclusively creates `path` (`O_EXCL`, so symlinks are never followed) with owner-only
/// permissions on Unix, and writes `content` to it. On a write failure the file is removed.
fn create_secret_file(path: &Path, name: &str, content: &[u8]) -> AnyhowResult {
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options
        .open(path)
        .with_context(|| format!("Couldn't create {name} file"))?;
    if let Err(e) = file.write_all(content).and_then(|_| file.sync_all()) {
        drop(file);
        let _ = std::fs::remove_file(path);
        return Err(e).with_context(|| format!("Couldn't write {name} file"));
    }
    Ok(())
}

/// Writes a file holding secret material (private keys, seed phrases).
///
/// See [`check_secret_path`] for which destinations are accepted. A new file is created
/// exclusively with mode `0o600` on Unix. When replacing an existing file, the content is first
/// written to a temporary file in the same directory, which is then renamed over the
/// destination, so the old file is kept if anything fails before the rename.
fn write_secret_file(path: &Path, name: &str, content: &[u8], overwrite: bool) -> AnyhowResult {
    check_secret_path(path, name, overwrite)?;
    // Nothing to preserve if the destination does not exist: create it directly.
    if !overwrite || std::fs::symlink_metadata(path).is_err() {
        return create_secret_file(path, name, content);
    }
    if path.file_name().is_none() {
        bail!("Invalid {name} file path {}", path.display());
    }
    // Short, destination-independent name, so it stays within file name length limits.
    let tmp_path = path.with_file_name(format!(".quill-{:016x}.tmp", rand::random::<u64>()));
    create_secret_file(&tmp_path, name, content)?;
    // Re-check right before replacing, to narrow the window for a swapped-in symlink. Note
    // that rename never follows a symlink at the destination; it replaces the link itself.
    if let Err(e) = check_secret_path(path, name, overwrite).and_then(|_| {
        std::fs::rename(&tmp_path, path).context(format!("Couldn't replace {name} file"))
    }) {
        let _ = std::fs::remove_file(&tmp_path);
        return Err(e);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::CliOpts;
    use clap::CommandFactory;

    #[test]
    fn check_cli() {
        CliOpts::command().debug_assert()
    }
}

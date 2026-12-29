//! The wallet file: the 32 secret bytes encrypted with the password (Argon2id and
//! XChaCha20-Poly1305), and the public addresses, readable without it.

use std::io::Write;
use std::path::Path;

use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use crate::address::Network;
use crate::Result;

const MEMORY_KIB: u32 = 64 * 1024;
const ITERATIONS: u32 = 3;

#[derive(Serialize, Deserialize)]
pub struct WalletFile {
    pub version: u32,
    pub network: Network,
    /// Unix time from which the chain may hold payments to this wallet (0: from the start).
    pub birthday: u64,
    pub secret: Secret,
    pub receive: Vec<String>,
    pub change: Vec<String>,
    /// Index of the current receiving address, and of the next change address.
    pub next_receive: usize,
    pub next_change: usize,
}

#[derive(Serialize, Deserialize)]
pub struct Secret {
    memory_kib: u32,
    iterations: u32,
    salt: String,
    nonce: String,
    data: String,
}

fn cipher(
    password: &str,
    salt: &[u8],
    memory_kib: u32,
    iterations: u32,
) -> Result<XChaCha20Poly1305> {
    let params = Params::new(memory_kib, iterations, 1, Some(32))
        .map_err(|e| format!("wallet file: {e}"))?;
    let mut key = Zeroizing::new([0u8; 32]);
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
        .hash_password_into(password.as_bytes(), salt, &mut key[..])
        .map_err(|e| format!("wallet file: {e}"))?;
    Ok(XChaCha20Poly1305::new_from_slice(&key[..]).expect("32-byte key"))
}

pub fn encrypt(entropy: &[u8; 32], password: &str, network: Network) -> Result<Secret> {
    let (mut salt, mut nonce) = ([0u8; 16], [0u8; 24]);
    for buffer in [&mut salt[..], &mut nonce[..]] {
        getrandom::getrandom(buffer).map_err(|e| format!("no randomness: {e}"))?;
    }
    let data = cipher(password, &salt, MEMORY_KIB, ITERATIONS)?
        .encrypt(
            XNonce::from_slice(&nonce),
            Payload {
                msg: entropy,
                aad: network.name().as_bytes(),
            },
        )
        .map_err(|_| "encryption failed".to_string())?;
    Ok(Secret {
        memory_kib: MEMORY_KIB,
        iterations: ITERATIONS,
        salt: hex::encode(salt),
        nonce: hex::encode(nonce),
        data: hex::encode(data),
    })
}

pub fn decrypt(secret: &Secret, password: &str, network: Network) -> Result<Zeroizing<[u8; 32]>> {
    let bytes = |text: &str| hex::decode(text).map_err(|_| "damaged wallet file".to_string());
    let (salt, nonce, data) = (
        bytes(&secret.salt)?,
        bytes(&secret.nonce)?,
        bytes(&secret.data)?,
    );
    if nonce.len() != 24 {
        return Err("damaged wallet file".into());
    }
    let plain = cipher(password, &salt, secret.memory_kib, secret.iterations)?
        .decrypt(
            XNonce::from_slice(&nonce),
            Payload {
                msg: &data,
                aad: network.name().as_bytes(),
            },
        )
        .map(Zeroizing::new)
        .map_err(|_| "wrong password (or damaged wallet file)".to_string())?;
    let entropy = plain
        .as_slice()
        .try_into()
        .map_err(|_| "damaged wallet file".to_string())?;
    Ok(Zeroizing::new(entropy))
}

pub fn load(path: &Path) -> Result<WalletFile> {
    let text = std::fs::read_to_string(path).map_err(|e| {
        format!(
            "cannot open the wallet {}: {e} (smolw create)",
            path.display()
        )
    })?;
    let file: WalletFile = serde_json::from_str(&text)
        .map_err(|e| format!("damaged wallet file {}: {e}", path.display()))?;
    if file.version != 1 || file.receive.is_empty() || file.next_receive >= file.receive.len() {
        return Err(format!(
            "unsupported or damaged wallet file {}",
            path.display()
        ));
    }
    Ok(file)
}

/// Writes a temporary file, then renames it over the old one.
pub fn save(path: &Path, file: &WalletFile) -> Result<()> {
    let failed = |e: std::io::Error| format!("cannot write the wallet {}: {e}", path.display());
    let text = serde_json::to_string_pretty(file).expect("serializable");
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir).map_err(failed)?;
    }
    let temporary = path.with_extension("tmp");
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut handle = options.open(&temporary).map_err(failed)?;
    handle
        .write_all(text.as_bytes())
        .and_then(|()| handle.sync_all())
        .map_err(failed)?;
    drop(handle);
    std::fs::rename(&temporary, path).map_err(failed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_password_opens_it() {
        let secret = encrypt(&[9; 32], "correct horse", Network::Regtest).unwrap();
        assert_eq!(
            *decrypt(&secret, "correct horse", Network::Regtest).unwrap(),
            [9; 32]
        );
        assert!(decrypt(&secret, "wrong horse", Network::Regtest).is_err());
        assert!(decrypt(&secret, "correct horse", Network::Main).is_err());
    }
}

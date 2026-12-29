//! ML-DSA-65 (NIST FIPS 204) through mldsa-native, the same library as the node.

use std::ffi::c_int;

use zeroize::Zeroizing;

use crate::Result;

pub const SEED_SIZE: usize = 32;
pub const PUBKEY_SIZE: usize = 1952;
pub const SECKEY_SIZE: usize = 4032;
pub const SIGNATURE_SIZE: usize = 3309;

/// Domain separation buffer of mldsa-native: 2 + 255 + 11 + 64 bytes.
const PREFIX_SIZE: usize = 332;

extern "C" {
    fn smol_mldsa_keypair_internal(pk: *mut u8, sk: *mut u8, seed: *const u8) -> c_int;
    fn smol_mldsa_prepare_domain_separation_prefix(
        prefix: *mut u8,
        ph: *const u8,
        phlen: usize,
        ctx: *const u8,
        ctxlen: usize,
        hashalg: c_int,
    ) -> usize;
    fn smol_mldsa_signature_internal(
        sig: *mut u8,
        m: *const u8,
        mlen: usize,
        pre: *const u8,
        prelen: usize,
        rnd: *const u8,
        sk: *const u8,
        externalmu: c_int,
    ) -> c_int;
    fn smol_mldsa_verify(
        sig: *const u8,
        m: *const u8,
        mlen: usize,
        ctx: *const u8,
        ctxlen: usize,
        pk: *const u8,
    ) -> c_int;
}

pub struct KeyPair {
    pub pubkey: Vec<u8>,
    seckey: Zeroizing<Vec<u8>>,
}

impl KeyPair {
    /// The key pair of a 32-byte seed (deterministic, FIPS 204 algorithm 6).
    pub fn from_seed(seed: &[u8; SEED_SIZE]) -> Self {
        let mut pubkey = vec![0; PUBKEY_SIZE];
        let mut seckey = Zeroizing::new(vec![0; SECKEY_SIZE]);
        // SAFETY: the buffers have the sizes mldsa-native expects for parameter set 65.
        let status = unsafe {
            smol_mldsa_keypair_internal(pubkey.as_mut_ptr(), seckey.as_mut_ptr(), seed.as_ptr())
        };
        assert_eq!(status, 0, "ML-DSA key generation failed");
        Self { pubkey, seckey }
    }

    /// Signs with fresh randomness (the "hedged" variant of FIPS 204).
    pub fn sign(&self, message: &[u8], context: &[u8]) -> Result<Vec<u8>> {
        if context.len() > 255 {
            return Err("ML-DSA context too long".into());
        }
        let mut random = Zeroizing::new([0u8; 32]);
        getrandom::getrandom(&mut random[..]).map_err(|e| format!("no randomness: {e}"))?;
        let mut prefix = [0u8; PREFIX_SIZE];
        let mut signature = vec![0; SIGNATURE_SIZE];
        // SAFETY: the buffers have the sizes mldsa-native expects; the prefix is computed
        // by mldsa-native itself for pure ML-DSA (hash algorithm 0, no pre-hash).
        let status = unsafe {
            let prefix_len = smol_mldsa_prepare_domain_separation_prefix(
                prefix.as_mut_ptr(),
                std::ptr::null(),
                0,
                context.as_ptr(),
                context.len(),
                0,
            );
            if prefix_len == 0 {
                return Err("ML-DSA signing failed".into());
            }
            smol_mldsa_signature_internal(
                signature.as_mut_ptr(),
                message.as_ptr(),
                message.len(),
                prefix.as_ptr(),
                prefix_len,
                random.as_ptr(),
                self.seckey.as_ptr(),
                0,
            )
        };
        if status != 0 {
            return Err("ML-DSA signing failed".into());
        }
        Ok(signature)
    }
}

pub fn verify(signature: &[u8], message: &[u8], context: &[u8], pubkey: &[u8]) -> bool {
    if signature.len() != SIGNATURE_SIZE || pubkey.len() != PUBKEY_SIZE || context.len() > 255 {
        return false;
    }
    // SAFETY: sizes checked above.
    unsafe {
        smol_mldsa_verify(
            signature.as_ptr(),
            message.as_ptr(),
            message.len(),
            context.as_ptr(),
            context.len(),
            pubkey.as_ptr(),
        ) == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::{Digest, Sha256};

    /// Reads a constant of the node's test vectors, computed by OpenSSL.
    fn vector(name: &str) -> Vec<u8> {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let header = ["../node", "../core"]
            .iter()
            .find_map(|d| {
                std::fs::read_to_string(root.join(d).join("src/test/mldsa_vectors.h")).ok()
            })
            .expect("mldsa_vectors.h");
        let start = header.find(&format!(" {name}{{")).expect(name);
        let body = &header[start..start + header[start..].find('}').unwrap()];
        hex::decode(body.split('"').skip(1).step_by(2).collect::<String>()).unwrap()
    }

    #[test]
    fn matches_openssl() {
        let keys = KeyPair::from_seed(&vector("SEED").try_into().unwrap());
        assert_eq!(
            Sha256::digest(&keys.pubkey).to_vec(),
            vector("PUBKEY_SHA256")
        );
        let (message, context) = (vector("MESSAGE"), vector("CONTEXT"));
        assert!(verify(
            &vector("SIGNATURE"),
            &message,
            &context,
            &keys.pubkey
        ));
        let ours = keys.sign(&message, &context).unwrap();
        assert!(verify(&ours, &message, &context, &keys.pubkey));
        assert!(!verify(&ours, &message, b"other", &keys.pubkey));
    }
}

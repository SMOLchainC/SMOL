//! All keys derive from 32 random bytes, written down as 24 words (BIP39 English list).

use bip39::{Language, Mnemonic};
use hmac::{Hmac, Mac};
use sha2::Sha512;
use zeroize::Zeroizing;

use crate::address::{self, Program};
use crate::mldsa::KeyPair;
use crate::Result;

pub struct Master {
    entropy: Zeroizing<[u8; 32]>,
    seed: Zeroizing<[u8; 64]>,
}

impl Master {
    pub fn generate() -> Result<Self> {
        let mut entropy = Zeroizing::new([0u8; 32]);
        getrandom::getrandom(&mut entropy[..]).map_err(|e| format!("no randomness: {e}"))?;
        Ok(Self::from_entropy(&entropy))
    }

    pub fn from_entropy(entropy: &[u8; 32]) -> Self {
        let phrase = Mnemonic::from_entropy(entropy).expect("32 bytes make 24 words");
        Self {
            entropy: Zeroizing::new(*entropy),
            seed: Zeroizing::new(phrase.to_seed_normalized("")),
        }
    }

    pub fn from_words(words: &str) -> Result<Self> {
        let words = Zeroizing::new(
            words
                .split_whitespace()
                .map(str::to_lowercase)
                .collect::<Vec<_>>()
                .join(" "),
        );
        if words.split(' ').count() != 24 {
            return Err("24 words are needed".into());
        }
        let phrase = Mnemonic::parse_in_normalized(Language::English, &words)
            .map_err(|e| format!("these words do not make a recovery phrase: {e}"))?;
        let entropy: [u8; 32] = phrase
            .to_entropy()
            .try_into()
            .map_err(|_| "24 words are needed".to_string())?;
        Ok(Self::from_entropy(&entropy))
    }

    pub fn words(&self) -> Zeroizing<String> {
        let phrase = Mnemonic::from_entropy(&self.entropy[..]).expect("32 bytes make 24 words");
        Zeroizing::new(phrase.to_string())
    }

    pub fn entropy(&self) -> &[u8; 32] {
        &self.entropy
    }

    /// Key pair number `index` of the receiving (`change` false) or change chain.
    pub fn keypair(&self, change: bool, index: u32) -> KeyPair {
        let mut mac = <Hmac<Sha512> as Mac>::new_from_slice(&self.seed[..]).expect("any key size");
        mac.update(b"SMOL/mldsa65");
        mac.update(&[u8::from(change)]);
        mac.update(&index.to_be_bytes());
        let output = Zeroizing::new(mac.finalize().into_bytes().to_vec());
        let mut seed = Zeroizing::new([0u8; 32]);
        seed.copy_from_slice(&output[..32]);
        KeyPair::from_seed(&seed)
    }

    pub fn program(&self, change: bool, index: u32) -> Program {
        address::program(&self.keypair(change, index).pubkey)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_words_same_keys() {
        let master = Master::from_entropy(&[7; 32]);
        let again = Master::from_words(&master.words().to_uppercase()).unwrap();
        assert_eq!(master.entropy(), again.entropy());
        assert_eq!(master.program(false, 3), again.program(false, 3));
        assert_ne!(master.program(false, 3), master.program(true, 3));
        assert_ne!(master.program(false, 3), master.program(false, 4));
        // A changed word breaks the checksum or the count.
        assert!(Master::from_words("abandon ".repeat(24).trim()).is_err());
    }

    /// The derivation must never change: restoring relies on it.
    #[test]
    fn derivation_is_frozen() {
        let master = Master::from_entropy(&[0; 32]);
        assert!(master.words().starts_with("abandon abandon"));
        assert!(master.words().ends_with(" art"));
        let address = address::encode(address::Network::Main, &master.program(false, 0));
        // Recomputed without this code: PBKDF2 and HMAC, then OpenSSL's ML-DSA key from the seed.
        assert_eq!(
            address,
            "smol1zsttqm7lhvnnxg9tm5rue5jxa4n8sylx5p97yhk46clfxrx2jzdnqwvny9s"
        );
    }
}

//! SMOL addresses: witness version 2, the SHA-256 of an ML-DSA-65 public key, in Bech32m.

use bech32::{segwit, Fe32, Hrp};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::Result;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Network {
    Main,
    Testnet4,
    Regtest,
}

impl Network {
    pub fn parse(name: &str) -> Result<Self> {
        match name {
            "main" => Ok(Self::Main),
            "testnet4" => Ok(Self::Testnet4),
            "regtest" => Ok(Self::Regtest),
            _ => Err(format!(
                "unknown network {name:?} (main, testnet4 or regtest)"
            )),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Main => "main",
            Self::Testnet4 => "testnet4",
            Self::Regtest => "regtest",
        }
    }

    pub fn hrp(self) -> &'static str {
        match self {
            Self::Main => "smol",
            Self::Testnet4 => "tsmol",
            Self::Regtest => "bcrt",
        }
    }

    /// Default port of the node's RPC interface.
    pub fn rpc_port(self) -> u16 {
        match self {
            Self::Main => 17332,
            Self::Testnet4 => 27332,
            Self::Regtest => 18443,
        }
    }

    /// Folder of this network inside the node's data directory.
    pub fn data_subdir(self) -> &'static str {
        match self {
            Self::Main => "",
            Self::Testnet4 => "testnet4",
            Self::Regtest => "regtest",
        }
    }
}

/// The 32 bytes an output commits to: the SHA-256 of the public key.
pub type Program = [u8; 32];

pub fn program(pubkey: &[u8]) -> Program {
    Sha256::digest(pubkey).into()
}

pub fn encode(network: Network, program: &Program) -> String {
    let hrp = Hrp::parse(network.hrp()).expect("valid prefix");
    let version = Fe32::try_from(2u8).expect("valid version");
    segwit::encode(hrp, version, program).expect("valid witness program")
}

pub fn decode(network: Network, address: &str) -> Result<Program> {
    let (hrp, version, program) =
        segwit::decode(address.trim()).map_err(|e| format!("bad address {address:?}: {e}"))?;
    if hrp.to_string().to_ascii_lowercase() != network.hrp() {
        return Err(format!(
            "{address} is not an address of the {} network",
            network.name()
        ));
    }
    match (version.to_u8(), Program::try_from(program)) {
        (2, Ok(program)) => Ok(program),
        _ => Err(format!(
            "{address} is not an ML-DSA address: SMOL only pays those (smol1z…)"
        )),
    }
}

/// The output script: OP_2 followed by the 32 bytes.
pub fn script(program: &Program) -> Vec<u8> {
    let mut script = vec![0x52, 0x20];
    script.extend_from_slice(program);
    script
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_and_refusals() {
        let program = program(b"some public key");
        let address = encode(Network::Main, &program);
        assert!(address.starts_with("smol1z"), "{address}");
        assert_eq!(decode(Network::Main, &address).unwrap(), program);
        assert!(decode(Network::Regtest, &address).is_err());
        // An address of an older kind (witness version 0) is refused.
        let old = segwit::encode(Hrp::parse("smol").unwrap(), segwit::VERSION_0, &[1; 20]).unwrap();
        assert!(decode(Network::Main, &old).is_err());
        let mut typo = address.clone();
        typo.pop();
        typo.push(if address.ends_with('q') { 'p' } else { 'q' });
        assert!(decode(Network::Main, &typo).is_err());
    }
}

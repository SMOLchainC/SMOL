//! Transactions spending and creating ML-DSA outputs, and the digest SMOL signs.

use sha2::{Digest, Sha256};

use crate::address::{self, Program};
use crate::mldsa::{KeyPair, PUBKEY_SIZE, SIGNATURE_SIZE};
use crate::Result;

/// Context string of SMOL's ML-DSA signatures.
pub const CONTEXT: &[u8] = b"SMOL";
/// Lets the transaction be replaced by one paying a higher fee.
const SEQUENCE: u32 = 0xffff_fffd;
const VERSION: u32 = 2;

#[derive(Clone, Debug)]
pub struct OutPoint {
    /// Transaction id in internal byte order (the reverse of its hexadecimal form).
    pub txid: [u8; 32],
    pub vout: u32,
}

/// An output owned by an ML-DSA key: every output this wallet spends or creates.
#[derive(Clone, Debug)]
pub struct Output {
    pub value: u64,
    pub program: Program,
}

pub struct Transaction {
    pub inputs: Vec<OutPoint>,
    pub outputs: Vec<Output>,
    pub locktime: u32,
    /// (signature, public key) of each input, once signed.
    pub witnesses: Vec<(Vec<u8>, Vec<u8>)>,
}

fn count_size(n: usize) -> usize {
    match n {
        0..=0xfc => 1,
        0xfd..=0xffff => 3,
        _ => 5,
    }
}

fn push_count(out: &mut Vec<u8>, n: usize) {
    match count_size(n) {
        1 => out.push(n as u8),
        3 => {
            out.push(0xfd);
            out.extend((n as u16).to_le_bytes());
        }
        _ => {
            out.push(0xfe);
            out.extend((n as u32).to_le_bytes());
        }
    }
}

fn push_bytes(out: &mut Vec<u8>, bytes: &[u8]) {
    push_count(out, bytes.len());
    out.extend_from_slice(bytes);
}

fn push_output(out: &mut Vec<u8>, output: &Output) {
    out.extend(output.value.to_le_bytes());
    push_bytes(out, &address::script(&output.program));
}

fn push_outpoint(out: &mut Vec<u8>, outpoint: &OutPoint) {
    out.extend(outpoint.txid);
    out.extend(outpoint.vout.to_le_bytes());
}

/// Virtual size (weight / 4) of a signed transaction with this many inputs and outputs.
pub fn vsize(inputs: usize, outputs: usize) -> u64 {
    let base = 4 + count_size(inputs) + inputs * 41 + count_size(outputs) + outputs * 43 + 4;
    let witness = 2 + inputs * (1 + 3 + SIGNATURE_SIZE + 3 + PUBKEY_SIZE);
    ((base * 4 + witness) as u64).div_ceil(4)
}

impl Transaction {
    pub fn serialize(&self, witness: bool) -> Vec<u8> {
        let mut out = VERSION.to_le_bytes().to_vec();
        if witness {
            out.extend([0x00, 0x01]);
        }
        push_count(&mut out, self.inputs.len());
        for input in &self.inputs {
            push_outpoint(&mut out, input);
            push_count(&mut out, 0); // empty scriptSig
            out.extend(SEQUENCE.to_le_bytes());
        }
        push_count(&mut out, self.outputs.len());
        for output in &self.outputs {
            push_output(&mut out, output);
        }
        if witness {
            for (signature, pubkey) in &self.witnesses {
                push_count(&mut out, 2);
                push_bytes(&mut out, signature);
                push_bytes(&mut out, pubkey);
            }
        }
        out.extend(self.locktime.to_le_bytes());
        out
    }

    pub fn txid(&self) -> String {
        let mut hash = Sha256::digest(Sha256::digest(self.serialize(false))).to_vec();
        hash.reverse();
        hex::encode(hash)
    }

    /// The digest input `index` signs: it commits to the whole transaction and to every
    /// spent output (same computation as SignatureHashMldsa in the node).
    pub fn sighash(&self, spent: &[Output], index: usize) -> [u8; 32] {
        let sha = |items: &mut dyn FnMut(&mut Vec<u8>)| {
            let mut bytes = Vec::new();
            items(&mut bytes);
            Sha256::digest(&bytes)
        };
        let prevouts = sha(&mut |b| self.inputs.iter().for_each(|i| push_outpoint(b, i)));
        let amounts = sha(&mut |b| spent.iter().for_each(|o| b.extend(o.value.to_le_bytes())));
        let scripts = sha(&mut |b| {
            spent
                .iter()
                .for_each(|o| push_bytes(b, &address::script(&o.program)))
        });
        let sequences = sha(&mut |b| {
            self.inputs
                .iter()
                .for_each(|_| b.extend(SEQUENCE.to_le_bytes()))
        });
        let outputs = sha(&mut |b| self.outputs.iter().for_each(|o| push_output(b, o)));

        let tag = Sha256::digest(b"SMOL/sighash");
        let mut hasher = Sha256::new();
        hasher.update(tag);
        hasher.update(tag);
        hasher.update(VERSION.to_le_bytes());
        hasher.update(self.locktime.to_le_bytes());
        for part in [prevouts, amounts, scripts, sequences, outputs] {
            hasher.update(part);
        }
        hasher.update((index as u32).to_le_bytes());
        hasher.finalize().into()
    }

    /// Signs every input with the key of the output it spends.
    pub fn sign(&mut self, spent: &[Output], keys: &[KeyPair]) -> Result<()> {
        if spent.len() != self.inputs.len() || keys.len() != self.inputs.len() {
            return Err("one spent output and one key per input are needed".into());
        }
        let mut witnesses = Vec::with_capacity(keys.len());
        for (index, key) in keys.iter().enumerate() {
            if address::program(&key.pubkey) != spent[index].program {
                return Err("a key does not match the output it has to spend".into());
            }
            let signature = key.sign(&self.sighash(spent, index), CONTEXT)?;
            witnesses.push((signature, key.pubkey.clone()));
        }
        self.witnesses = witnesses;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mldsa;

    #[test]
    fn signed_size_and_signatures() {
        let keys: Vec<KeyPair> = [[1; 32], [2; 32]].iter().map(KeyPair::from_seed).collect();
        let spent: Vec<Output> = keys
            .iter()
            .map(|k| Output {
                value: 1000,
                program: address::program(&k.pubkey),
            })
            .collect();
        let mut transaction = Transaction {
            inputs: vec![
                OutPoint {
                    txid: [3; 32],
                    vout: 0,
                },
                OutPoint {
                    txid: [4; 32],
                    vout: 1,
                },
            ],
            outputs: vec![spent[0].clone(), spent[1].clone()],
            locktime: 7,
            witnesses: Vec::new(),
        };
        transaction.sign(&spent, &keys).unwrap();
        let weight = transaction.serialize(false).len() * 3 + transaction.serialize(true).len();
        assert_eq!(weight.div_ceil(4) as u64, vsize(2, 2));
        for (index, (signature, pubkey)) in transaction.witnesses.iter().enumerate() {
            let digest = transaction.sighash(&spent, index);
            assert!(mldsa::verify(signature, &digest, CONTEXT, pubkey));
        }
        assert!(transaction.sign(&spent, &keys[..1]).is_err());
    }
}

# SMOL: A Post-Quantum Proof-of-Work Blockchain

White paper, draft 0.2 (December 2026)

## Abstract

SMOL is an experimental, open-source blockchain secured by proof of work, in which spending is authorized by post-quantum signatures from the very first block. It uses ML-DSA, the lattice-based signature standard published by NIST [1] to resist attacks by quantum computers, together with a ledger of unspent outputs, blocks of up to 20 MB, mining on ordinary processors and a fixed block reward capped at 8 billion units.

This document describes a design that is being implemented. The source code is public, but there is no release and no network is running.

## 1. Motivation

Most blockchains in use today protect ownership with elliptic-curve signatures. Shor's algorithm, run on a large fault-tolerant quantum computer, would recover a private key from its public key. No such machine exists today, but a blockchain is permanent, revealed public keys stay visible forever, and moving a live network to new cryptography is slow and contentious. SMOL is post-quantum from its first block, with nothing to migrate.

Design goals:

1. Spending authorization that resists quantum computers.
2. Standardized and widely reviewed cryptography, nothing home-made.
3. A simple ledger design, with as few new mechanisms as possible.
4. Mining on ordinary computers.

Non-goals: throughput records, smart contracts, markets or price.

## 2. Parameters

| Parameter | Value |
|---|---|
| Signatures | ML-DSA-65 (FIPS 204) |
| Proof of work | RandomX |
| Maximum block size | 20,000,000 bytes |
| Target block interval | 10 minutes |
| Difficulty adjustment | every block |
| Block reward | 5,000 SMOL, constant |
| Maximum supply | 8,000,000,000 SMOL |
| Decimal places | 8 |
| Addresses | Bech32m, prefix `smol1` |

## 3. Transactions

SMOL records ownership as unspent transaction outputs: a transaction spends existing outputs and creates new ones. There is a single way to own an output:

- the output commits to the SHA-256 hash of an ML-DSA-65 public key, under an output version number;
- to spend it, a transaction reveals the public key and provides a signature;
- the signature covers a digest committing to the transaction and to the amounts being spent.

No elliptic-curve signature is accepted, since keeping one would defeat the purpose. Spending conditions such as multi-signature are left for a later output version.

### 3.1 Addresses

An address encodes the key hash with Bech32m, using the human-readable part `smol`, and looks like `smol1z…`. The encoding has a strong checksum, which catches typing errors, and the prefix keeps SMOL addresses distinct from those of other networks.

### 3.2 Wallets

A wallet derives all its keys from one master seed. ML-DSA key generation is deterministic from a 32-byte seed. New addresses cannot be derived from public data alone, so a watch-only wallet has to be given its addresses.

### 3.3 Size

An ML-DSA-65 public key is 1,952 bytes and a signature is 3,309 bytes, against about 33 and 72 bytes for elliptic-curve signatures. A typical payment with one input and two outputs is about 5.4 kB. This is the main cost of the design and the reason for large blocks.

## 4. Blocks

The maximum block size is 20,000,000 bytes, and size is the only block limit. A full block holds about 3,700 typical payments, or about 6 per second.

If every block were full, the chain would grow by about 2.9 GB per day (about 1 TB per year). Nodes can discard old block data once they have verified it.

## 5. Consensus and mining

**Chain selection.** Nodes follow the valid chain with the most accumulated work.

**Proof of work** is RandomX [2], an algorithm designed for general-purpose processors and built to minimize the advantage of specialized hardware. Verification needs 256 MiB of memory, and mining at full speed about 2 GiB. The RandomX key is taken from an earlier block and changes periodically.

**Difficulty** is adjusted at every block with an exponential rule that measures how far the chain is ahead of or behind its schedule, so that it does not stall when miners leave.

**Software.** A node (`smold`, `smol-cli`), a wallet used from the command line or as a desktop application for Windows, Linux and macOS, and a separate miner, `smol-miner`, which requests work from the node and returns solved blocks.

## 6. Issuance

Every block creates 5,000 SMOL, with no halving, until 8,000,000,000 SMOL have been issued: 1,600,000 blocks, or about 30 years at 10-minute intervals. After that, miners receive transaction fees only. There is no premine and no reserved allocation. The output of the genesis block cannot be spent.

## 7. Security

### 7.1 Quantum computers

- **Signatures.** ML-DSA was standardized by NIST in August 2024 [1]. SMOL uses ML-DSA-65, security category 3.
- **Hashes.** Grover's algorithm gives at most a quadratic speed-up against SHA-256, which leaves a wide margin.
- **Defence in depth.** An unspent output reveals only the hash of its public key, as long as the address is not reused.
- **Proof of work.** A quantum speed-up for mining is not a practical concern today.

### 7.2 AI-assisted cryptanalysis

AI systems can now find real weaknesses in cryptographic designs. In 2026, an AI-assisted attack on HAWK, a candidate post-quantum signature scheme, led its authors to withdraw it; the schemes already standardized by NIST were not affected [3][4]. No algorithm can be proven safe against all future analysis, by people or by machines, and SMOL does not claim to be "AI-proof". Its approach is:

- only published, standardized and heavily studied algorithms;
- a security level above the minimum;
- an implementation whose memory safety and timing behaviour are checked by machine, mldsa-native [5];
- room to change: a new signature scheme can be added as a new output version, for example the hash-based SLH-DSA [6], whose security rests on hash functions alone.

## 8. Uses

- **Timestamping.** Recording the hash of a document in a data-only output gives durable evidence that the document existed when the block was mined.
- **Testbed.** Studying how post-quantum signatures behave in a proof-of-work system: storage, bandwidth, validation time and propagation of large blocks.

## 9. Roadmap

Development started in December 2026, in this order:

1. Set up the node and its test suite. *Done.*
2. Define the SMOL network identity and genesis block. *Done.*
3. Set the monetary parameters. *Done.*
4. Enable 20 MB blocks. *Done.*
5. Add ML-DSA to consensus. *Done.*
6. Build a wallet: command line, then a desktop application.
7. Add RandomX and per-block difficulty adjustment.
8. Write the miner and test with several nodes.
9. Publish the release.

## 10. Limitations

- SMOL is experimental. Its design and code have not been independently audited. Do not rely on it to protect anything of value.
- A network with little mining power can be taken over by a single participant (a "51% attack").
- Large signatures cost storage and bandwidth.
- Once issuance ends, security would rest on fees alone.

## 11. Nature of the project and legal notice

SMOL is a research and learning project about blockchain technology. Its native units exist only to run the protocol (block rewards and transaction fees). The project does not sell them, gives them no price, and does not offer them as a means of payment or an investment. They are not connected to any token on another network, and no such token can be converted into them.

Activities involving crypto-assets, including mining, are restricted or prohibited in some countries. Check the law that applies to you before running the software.

## References

1. NIST FIPS 204, *Module-Lattice-Based Digital Signature Standard*, 2024. <https://csrc.nist.gov/pubs/fips/204/final>
2. RandomX. <https://github.com/tevador/RandomX>
3. Anthropic, *Discovering cryptographic weaknesses*, 2026. <https://www.anthropic.com/research/discovering-cryptographic-weaknesses>
4. Leiden University, *AI helps uncover weakness in cryptographic method*, 2026. <https://www.universiteitleiden.nl/en/news/2026/08/ai-helps-uncover-weakness-in-cryptographic-method-of-leiden-researchers>
5. mldsa-native. <https://github.com/pq-code-package/mldsa-native>
6. NIST FIPS 205, *Stateless Hash-Based Digital Signature Standard*, 2024. <https://csrc.nist.gov/pubs/fips/205/final>

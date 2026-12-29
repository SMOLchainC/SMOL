//! SMOL wallet: keys derived from 24 words, ML-DSA-65 signatures, a SMOL node for the chain.
//!
//! The command-line program is in main.rs; a desktop application can use this library.

pub mod address;
pub mod amount;
pub mod keys;
pub mod mldsa;
pub mod rpc;
pub mod store;
pub mod tx;
pub mod wallet;

pub type Result<T> = std::result::Result<T, String>;

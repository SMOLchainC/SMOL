# Contributing to SMOL

SMOL is in early development. The node's source is in [`node/`](node/); the [white paper](WHITEPAPER.md) describes the design. Today the most useful contribution is to review the code, in particular the consensus changes and the signatures, and the design.

## Where help is needed

- Review of the consensus changes and of the ML-DSA code
- Wallet: command line, then a desktop application for Windows, Linux and macOS
- RandomX proof of work and per-block difficulty adjustment
- The miner, `smol-miner` (Rust)
- Test networks with several nodes
- Design and cryptography review, documentation

## How to take part

1. Open an issue to discuss an idea or report a problem, before any large change.
2. Fork the repository and work on a branch.
3. Build the node and run its tests: see [node/README.md](node/README.md).
4. Open a pull request.

Code, comments, commit messages and documentation are written in English. Contributions are accepted under the [MIT license](LICENSE).

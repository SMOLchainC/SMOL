# SMOL

SMOL is an experimental post-quantum proof-of-work blockchain.

Website: <https://smol.cooo.in>

> **Status: early development.** The node's source is in [`node/`](node/). There is no release and no network is running. The code has not been audited: do not rely on it to protect anything of value.

## Progress

| Part | State |
|---|---|
| Node and test suite | done |
| Network identity and genesis blocks | done |
| Money: 8 decimals, 5,000 SMOL per block, 8 billion cap | done |
| 20 MB blocks | done |
| ML-DSA-65 signatures in consensus, `smol1z…` addresses | done |
| Wallet: command line, then a desktop application for Windows, Linux and macOS | next |
| RandomX proof of work, difficulty adjusted at every block | to do |
| Miner, `smol-miner` | to do |
| Tests with several nodes, first release | to do |

The proof of work in the current code is still SHA-256: RandomX replaces it before any launch.

## Design

- ML-DSA-65 post-quantum signatures (NIST FIPS 204)
- RandomX proof of work, mined on ordinary CPUs
- 20 MB blocks, 10-minute target, difficulty adjusted at every block
- Bech32m addresses with the `smol` prefix
- Constant block reward with no halving, capped at 8 billion units, no premine

## Build and test

See [node/README.md](node/README.md).

## Mining

The miner, `smol-miner`, is not written yet, and no binaries are published. Releases will appear on the [releases page](https://github.com/SMOLchainC/SMOL/releases).

## Documentation

- [White paper](WHITEPAPER.md) (draft 0.2)

## Contributing

Help is welcome: see [CONTRIBUTING.md](CONTRIBUTING.md).

## Nature of the project

SMOL is a research and learning project about blockchain technology. Its native units exist only to run the protocol (block rewards and transaction fees). The project does not sell them, gives them no price, and does not offer them as a means of payment or an investment. They are not connected to any token on another network.

Activities involving crypto-assets, including mining, are restricted or prohibited in some countries. Check the law that applies to you before running the software.

## License

MIT, see [LICENSE](LICENSE). The node is derived from open-source software under the same license: the copyright notices of its authors are in [node/COPYING](node/COPYING) and in the source files.

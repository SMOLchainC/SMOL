# SMOL

SMOL is an experimental post-quantum proof-of-work blockchain.

Website: <https://smol.cooo.in>

> **Status: design stage.** There is no code, network or release yet. Development is planned to start in early 2027.

## Design

- ML-DSA-65 post-quantum signatures (NIST FIPS 204)
- RandomX proof of work, mined on ordinary CPUs
- 20 MB blocks, 10-minute target, difficulty adjusted at every block
- Bech32m addresses with the `smol` prefix
- Constant block reward with no halving, capped at 8 billion units, no premine

## Mining

The node and the miner, `smol-miner`, are not released yet. Releases will be published on the [releases page](https://github.com/SMOLchainC/SMOL/releases).

## Documentation

- [White paper](WHITEPAPER.md) (draft 0.1)

## Contributing

Help is welcome: see [CONTRIBUTING.md](CONTRIBUTING.md).

## Nature of the project

SMOL is a research and learning project about blockchain technology. Its native units exist only to run the protocol (block rewards and transaction fees). The project does not sell them, gives them no price, and does not offer them as a means of payment or an investment. They are not connected to any token on another network.

Activities involving crypto-assets, including mining, are restricted or prohibited in some countries. Check the law that applies to you before running the software.

## License

The code will be released under the MIT license.

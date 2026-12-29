# SMOL

SMOL is an experimental post-quantum proof-of-work blockchain.

Website: <https://smol.cooo.in>

> **Status: early development, first test release.** Only test networks run: the main network is not open yet, and no coin has any value. The code has not been audited: do not rely on it to protect anything of value.

## Download and try

Everything is on the [releases page](https://github.com/SMOLchainC/SMOL/releases/tag/v0.1.0-test): the node, the command-line wallet `smolw` and a simple miner.

| System | File |
|---|---|
| Windows 10 or 11, 64-bit | [SMOL-0.1.0-test-win64-setup.exe](https://github.com/SMOLchainC/SMOL/releases/download/v0.1.0-test/SMOL-0.1.0-test-win64-setup.exe) |
| Linux, 64-bit (Ubuntu 22.04, Debian 12 or newer) | [smol-0.1.0-test-linux-x86_64.tar.gz](https://github.com/SMOLchainC/SMOL/releases/download/v0.1.0-test/smol-0.1.0-test-linux-x86_64.tar.gz) |
| macOS | not yet |

**Windows:** run the installer, then, in the Start menu, folder SMOL:

1. **SMOL node**: keep its window open.
2. **SMOL mining**: the first time, it creates your wallet (write down the 24 words), then mines test coins.
3. **SMOL wallet**: `smolw balance`, `smolw history`, `smolw send <address> <amount>`.

**Linux:** extract the archive, run `./start-node.sh` in one terminal and `./mine.sh` in another; `./smolw --help` lists the wallet commands.

A test block takes a few seconds to a few minutes on one processor core. The programs are not signed yet: your system or antivirus may warn. Compare your download with [SHA256SUMS.txt](https://github.com/SMOLchainC/SMOL/releases/download/v0.1.0-test/SHA256SUMS.txt).

There is no public node yet: each node mines its own chain. To join two computers on one network, on one of them: `smol-cli -testnet4 addnode <address of the other>:27333 add`.

## Progress

| Part | State |
|---|---|
| Node and test suite | done |
| Network identity and genesis blocks | done |
| Money: 8 decimals, 5,000 SMOL per block, 8 billion cap | done |
| 20 MB blocks | done |
| ML-DSA-65 signatures in consensus, `smol1z…` addresses | done |
| Command-line wallet, `smolw` | done, in the test release |
| Desktop wallet for Windows, Linux and macOS | next |
| RandomX proof of work, difficulty adjusted at every block | to do |
| Miner, `smol-miner` | to do |
| macOS release | to do |

The proof of work in the current code is still SHA-256: RandomX replaces it before the main network opens.

## Design

- ML-DSA-65 post-quantum signatures (NIST FIPS 204)
- RandomX proof of work, mined on ordinary CPUs
- 20 MB blocks, 10-minute target, difficulty adjusted at every block
- Bech32m addresses with the `smol` prefix
- Constant block reward with no halving, capped at 8 billion units, no premine

## Source code

| Folder | Content |
|---|---|
| [node/](node/) | the node, `smold`, and its command line, `smol-cli` |
| [wallet/](wallet/) | the command-line wallet, `smolw` (Rust) |
| [packaging/](packaging/) | the Windows installer and the Linux scripts |

To build them yourself: [BUILD.md](BUILD.md).

## Documentation

- [White paper](WHITEPAPER.md) (draft 0.2)

## Contributing

Help is welcome: see [CONTRIBUTING.md](CONTRIBUTING.md).

## Nature of the project

SMOL is a research and learning project about blockchain technology. Its native units exist only to run the protocol (block rewards and transaction fees). The project does not sell them, gives them no price, and does not offer them as a means of payment or an investment. They are not connected to any token on another network.

Activities involving crypto-assets, including mining, are restricted or prohibited in some countries. Check the law that applies to you before running the software.

## License

MIT, see [LICENSE](LICENSE). The node is derived from open-source software under the same license: the copyright notices of its authors are in [node/COPYING](node/COPYING) and in the source files.

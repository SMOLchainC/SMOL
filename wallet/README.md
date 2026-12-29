# smolw: the SMOL command-line wallet

**Experimental and not audited. There is no SMOL main network yet, and no coin has any value.**

`smolw` is a small wallet for the SMOL chain. Its keys are post-quantum (ML-DSA-65, FIPS 204) and
never leave your computer. It uses your own SMOL node to see balances and to send transactions.

Ready-made programs for Windows and Linux: [releases](https://github.com/SMOLchainC/SMOL/releases).

## How it works

- One secret, 32 random bytes, written down as 24 words (BIP39 English list).
- Every address has its own ML-DSA-65 key derived from that secret, so the words are the whole backup.
- The wallet file holds the secret encrypted with your password (Argon2id, XChaCha20-Poly1305),
  and your public addresses.
- The node follows those addresses in a wallet of its own that holds no key. `smolw` builds and
  signs the transactions itself.

## Build

You need [Rust](https://rustup.rs) and a C compiler (Visual Studio Build Tools on Windows, gcc or
clang elsewhere). From this folder:

```sh
cargo test
cargo build --release
```

The program is `target/release/smolw` (`smolw.exe` on Windows). Tested on Windows and Linux.

## Use

Start your node (`smold -testnet4`), then (new wallets are on the test network until the main
network opens):

```sh
smolw create                  # new wallet: write down the 24 words
smolw address                 # address to receive on (--new for another one)
smolw balance
smolw send <address> 12.5     # shows the fee and asks before sending ("all" sends everything)
smolw history
smolw words                   # show the words again
smolw restore                 # rebuild a wallet from its words
```

`smolw --help` lists the options. By default the wallet file is in your user folder and the node is
the one of this computer, found through its cookie file (`--datadir`, `--cookie`, `--rpc`).
On Windows, double-clicking `smolw.exe` opens a `smolw>` prompt that takes these commands.

## Try it without any value

The local test network mines blocks at once:

```sh
smold -regtest -mldsaonly           # keep it running, in another terminal
smolw --network regtest --file test.json create
smol-cli -regtest generatetoaddress 101 <address>
smolw --file test.json balance
```

## Security

- Write the 24 words on paper and keep them offline. Anyone who reads them can take the coins;
  without them and without the wallet file, the coins are lost. No one can reset them.
- The wallet file is only as strong as its password.
- The connection to the node is plain HTTP: use a node on your own computer, or reach it through an
  SSH tunnel.
- The node is trusted for the balance and the history it reports. It cannot spend your coins.

## Addresses, for other implementations

1. The 24 words give the 64-byte BIP39 seed (empty passphrase).
2. Address number `i` of chain `c` (0 receiving, 1 change) uses the ML-DSA-65 key generated from the
   first 32 bytes of HMAC-SHA512(seed, `"SMOL/mldsa65"` || `c` (1 byte) || `i` (4 bytes, big-endian)).
3. The address is the Bech32m form, witness version 2, of SHA256(public key), with the prefix
   `smol` (main), `tsmol` (testnet4) or `bcrt` (regtest).

## License

MIT. The ML-DSA code is [mldsa-native](https://github.com/pq-code-package/mldsa-native), used from
the node's source tree.

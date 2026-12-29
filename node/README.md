# SMOL node

`smold`, the SMOL node, and `smol-cli`, its command-line client. The node is derived from an open-source node implementation (upstream v32.2, commit `361336edc54e`): see [COPYING](COPYING) for its authors' copyright notices and the MIT license.

**Status:** experimental, not audited, no network running. The proof of work is still SHA-256; RandomX replaces it before any launch. The wallet inherited from upstream creates address types that SMOL refuses: do not use it. A new wallet comes next.

## Build (Ubuntu 24.04)

```sh
sudo apt-get install build-essential cmake pkgconf python3 libboost-dev libsqlite3-dev libcapnp-dev capnproto
cmake -B build
cmake --build build -j "$(nproc)"
```

## Test

```sh
ctest --test-dir build -j "$(nproc)"
build/test/functional/test_runner.py -j "$(nproc)"
```

## Try it on a local network

```sh
build/bin/smold -regtest -mldsaonly -daemonwait
build/bin/smol-cli -regtest getblockchaininfo
build/bin/smol-cli -regtest stop
```

`-mldsaonly` applies the SMOL rules to the local test network: every output belongs to an ML-DSA-65 key or only carries data.

## Changes to upstream

One commit each:

- network identity: name, ports, address prefixes, genesis blocks (`src/kernel/chainparams.cpp`);
- money: 8 decimals, 5,000 SMOL per block with no halving, 8 billion cap;
- 20 MB blocks;
- ML-DSA-65 signatures (`src/consensus/mldsa.h`, `src/script/interpreter.cpp`, `src/crypto/mldsa65.cpp`), with the [mldsa-native](https://github.com/pq-code-package/mldsa-native) library in `src/mldsa-native/`.

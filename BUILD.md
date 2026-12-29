# Building SMOL

The released programs are built from this repository with the steps below. `SMOL_MAINNET_CLOSED=ON`
is used for test releases made before the main network opens: the node then refuses to run it.

## Node

Needs GCC 12.1+ or Clang 17+, CMake 3.22+ and make. See also [node/README.md](node/README.md).

### Linux, with the system libraries

```sh
sudo apt install build-essential cmake pkgconf python3 libboost-dev libsqlite3-dev
cd node
cmake -B build -DSMOL_MAINNET_CLOSED=ON -DENABLE_IPC=OFF
cmake --build build -j"$(nproc)"      # build/bin/smold, build/bin/smol-cli
```

### Portable binaries (as released)

`node/depends` builds the libraries from their sources, so the programs run on other systems.
On Linux (the release is built on Ubuntu 22.04, with its `gcc-12` and `g++-12` packages):

```sh
cd node
make -C depends HOST=x86_64-pc-linux-gnu CC=gcc-12 CXX=g++-12 NO_QT=1 NO_ZMQ=1 NO_USDT=1 NO_IPC=1 -j"$(nproc)"
cmake -B build --toolchain depends/x86_64-pc-linux-gnu/toolchain.cmake \
  -DCMAKE_BUILD_TYPE=Release -DSMOL_MAINNET_CLOSED=ON -DBUILD_GUI=OFF -DBUILD_TESTS=OFF -DENABLE_IPC=OFF \
  -DAPPEND_LDFLAGS='-static-libstdc++ -static-libgcc'
cmake --build build -j"$(nproc)"
```

For Windows, from Linux, with `g++-mingw-w64-x86-64-posix`:

```sh
cd node
make -C depends HOST=x86_64-w64-mingw32 NO_QT=1 NO_ZMQ=1 NO_USDT=1 -j"$(nproc)"
cmake -B build --toolchain depends/x86_64-w64-mingw32/toolchain.cmake \
  -DCMAKE_BUILD_TYPE=Release -DSMOL_MAINNET_CLOSED=ON -DBUILD_GUI=OFF -DBUILD_TESTS=OFF
cmake --build build -j"$(nproc)"
```

## Wallet

Needs [Rust](https://rustup.rs) and a C compiler. See [wallet/README.md](wallet/README.md).

```sh
cd wallet
cargo build --release --locked        # target/release/smolw
```

The Linux release is linked statically:

```sh
rustup target add x86_64-unknown-linux-musl
CC_x86_64_unknown_linux_musl=musl-gcc cargo build --release --locked --target x86_64-unknown-linux-musl
```

## Packages

- Windows installer: put `smold.exe`, `smol-cli.exe`, `smolw.exe`, the files of
  [packaging/windows](packaging/windows) (with Windows line endings), `LICENSE.txt` (a copy of
  [node/COPYING](node/COPYING)) and `THIRD-PARTY.txt` (the licenses of the libraries) in one folder,
  then, with [NSIS](https://nsis.sourceforge.io):
  `makensis -DVERSION=0.1.1 -DSOURCE=<folder> -DOUTPUT=<folder>/SMOL-setup.exe packaging/windows/smol.nsi`
- Linux archive: the same programs with [packaging/linux](packaging/linux), `LICENSE.txt` and
  `THIRD-PARTY.txt`, in a `tar.gz`.
- Wallet only (`.zip` for Windows, `.tar.gz` for Linux): `smolw`, [packaging/smolw/README.txt](packaging/smolw/README.txt),
  `LICENSE.txt` (a copy of [LICENSE](LICENSE)) and `THIRD-PARTY.txt`.

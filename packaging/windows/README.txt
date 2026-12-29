SMOL 0.1.0 - TEST release
Experimental and not audited. The coins of the test network have no value.
The main network is not open yet: this version only runs test networks.

In the Start menu, folder SMOL:

  1. SMOL node     runs a node of the test network (testnet4). Keep its window open.
  2. SMOL mining   the first time, creates your wallet (write down the 24 words), then mines
                   test coins to it. 5,000 SMOL per block; a block's reward can be spent after
                   100 more blocks.
  3. SMOL wallet   a window for smolw commands:
                     smolw balance
                     smolw address
                     smolw send <address> <amount>
                     smolw history
                   "smolw --help" lists them all.

There is no public node to connect to yet: your node mines its own chain. To connect two computers
of yours on the same network, let smold through the Windows firewall on both (private networks),
then on one of them, in the "SMOL wallet" window, with the address of the other one:
  smol-cli -testnet4 addnode 192.168.1.20:27333 add

Windows may warn that these programs are not signed: expected for a test release.

Where things are
  Programs      this folder
  Node data     %LOCALAPPDATA%\SMOL
  Wallet        %APPDATA%\smol-wallet\wallet.json
Uninstalling removes the programs only. Your data and your wallet stay.

Local tests with instant blocks: smold -regtest -mldsaonly, then smol-cli -regtest ...
and smolw --network regtest --file test.json create

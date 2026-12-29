SMOL 0.1.1 - TEST release (Linux, 64 bits)
Experimental and not audited. The coins of the test network have no value.
The main network is not open yet: this version only runs test networks.
Runs on Ubuntu 22.04, Debian 12 and newer.

In a terminal, in this folder:

  ./start-node.sh     runs a node of the test network (testnet4). Keep it open.

In a second terminal:

  ./mine.sh           the first time, creates your wallet (write down the 24 words), then mines
                      test coins to it. 5,000 SMOL per block; a block's reward can be spent after
                      100 more blocks.
  ./smolw balance
  ./smolw address
  ./smolw send <address> <amount>
  ./smolw history
  ./smolw --help      lists all commands

There is no public node to connect to yet: your node mines its own chain. To connect two computers
of yours on the same network (port 27333 open on both), on one of them, with the address of the
other one:
  ./smol-cli -testnet4 addnode 192.168.1.20:27333 add

Where things are
  Node data     ~/.smol
  Wallet        ~/.smol-wallet/wallet.json
To remove SMOL, delete this folder. Your data and your wallet stay.

Local tests with instant blocks: ./smold -regtest -mldsaonly, then ./smol-cli -regtest ...
and ./smolw --network regtest --file test.json create

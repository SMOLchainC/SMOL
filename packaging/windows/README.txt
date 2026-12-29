SMOL 0.1.1 - TEST release
Experimental and not audited. The coins of the test network have no value.
The main network is not open yet: this version only runs test networks.

Double-click the SMOL icon on the desktop (or in the Start menu, folder SMOL):

  1  Mine test coins  starts the node if needed; the first time, creates your wallet (write down
                      the 24 words), then mines. 5,000 SMOL per block; a block's reward can be
                      spent after 100 more blocks.
  2  Wallet           a window for smolw commands:
                        smolw create     (first time)
                        smolw address
                        smolw balance
                        smolw send <address> <amount>
                        smolw history
                      "smolw --help" lists them all.
  3  Node only        runs a node of the test network (testnet4). Keep its window open.

Double-clicking smolw.exe also opens the wallet; double-clicking smold.exe runs the node.

There is no public node to connect to yet: your node mines its own chain. To connect two computers
of yours on the same network, let smold through the Windows firewall on both (private networks),
then on one of them, in the "Wallet" window, with the address of the other one:
  smol-cli -testnet4 addnode 192.168.1.20:27333 add

Windows may warn that these programs are not signed: expected for a test release.

Where things are
  Programs      this folder
  Node data     %LOCALAPPDATA%\SMOL
  Wallet        %APPDATA%\smol-wallet\wallet.json
Uninstalling removes the programs only. Your data and your wallet stay.
To update: close the SMOL windows, then run the new installer. Data and wallet stay.

Local tests with instant blocks: smold -regtest -mldsaonly, then smol-cli -regtest ...
and smolw --network regtest --file test.json create

smolw @VERSION@ - the command-line wallet of SMOL (TEST release)
Experimental and not audited. The coins of the test network have no value.
The main network is not open yet: new wallets are on the test network (testnet4).

Windows: extract the zip, then double-click smolw.exe. A "smolw>" prompt opens: type a command and
press Enter (exit closes it).
Linux:   extract the archive, then run ./smolw <command> from its folder.

  create                    new wallet: write down the 24 words and keep them offline
  address                   your address, to receive on
  restore                   your wallet from its 24 words
  balance, history          what you have and what moved
  send <address> <amount>   pay
  --help                    every command and option

Creating a wallet and showing its address work on their own. restore, balance, history and send
talk to a SMOL node running on this computer. The full package (node, wallet and miner) is on
https://github.com/SMOLchainC/SMOL/releases and https://smol.cooo.in

Your wallet file: %APPDATA%\smol-wallet\wallet.json (Linux: ~/.smol-wallet/wallet.json). The full
SMOL package uses the same file. Without your password and your 24 words the coins are lost, and
anyone who has the words can take them.

Windows may warn that smolw is not signed: expected for a test release.

#!/bin/sh
# Mines test coins of the SMOL test network to your wallet, with one processor core.
cd "$(dirname "$0")" || exit 1

# The node may still be starting: keep trying for about half a minute.
tries=0
until ./smol-cli -testnet4 getblockcount >/dev/null 2>&1; do
    tries=$((tries + 1))
    [ "$tries" -eq 1 ] && echo "Waiting for the node..."
    if [ "$tries" -ge 30 ]; then
        echo "The node is not running: run ./start-node.sh in another terminal first."
        exit 1
    fi
    sleep 1
done

if [ ! -f "$HOME/.smol-wallet/wallet.json" ]; then
    echo "No wallet yet: creating one. Write down the 24 words it shows."
    ./smolw create || exit 1
    printf 'Press Enter once they are written down...'
    read -r _
    clear 2>/dev/null
fi
address=$(./smolw address) || exit 1
case $address in
    tsmol1*) ;;
    *) echo "Your wallet is not a test network wallet: see README.txt."; exit 1 ;;
esac

echo "Mining to $address"
echo "A block takes from a few seconds to a few minutes. Stop with Ctrl+C."
while :; do
    result=$(./smol-cli -testnet4 -rpcclienttimeout=0 generatetoaddress 1 "$address" 5000000) || {
        echo "The node stopped answering."
        exit 1
    }
    case $result in
        *0000*) echo "$(date +%T)  block $(./smol-cli -testnet4 getblockcount) mined" ;;
    esac
done

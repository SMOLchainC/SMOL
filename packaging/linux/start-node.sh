#!/bin/sh
# A node of the SMOL test network. Stop it with Ctrl+C.
cd "$(dirname "$0")" || exit 1
exec ./smold -testnet4 -natpmp=0 -listenonion=0

#!/usr/bin/env python3
# Copyright (c) 2026 SMOL developers
# Distributed under the MIT software license, see the accompanying
# file COPYING or http://www.opensource.org/licenses/mit-license.php.
"""Test a chain where every output belongs to an ML-DSA key (-mldsaonly).

Signatures are covered by the unit tests (mldsa_chain_tests). Here:
- blocks paying to a smol1z-type address (witness version 2) are mined;
- blocks paying to an older output type are refused;
- -reindex rebuilds the same chain, genesis block included.
"""
import hashlib

from test_framework.descriptors import descsum_create
from test_framework.test_framework import BitcoinTestFramework
from test_framework.util import (
    assert_equal,
    assert_raises_rpc_error,
)


class SmolMldsaTest(BitcoinTestFramework):
    def set_test_params(self):
        self.num_nodes = 1
        self.setup_clean_chain = True
        self.extra_args = [["-mldsaonly"]]

    def run_test(self):
        node = self.nodes[0]

        self.log.info("Mine to an ML-DSA key hash")
        # OP_2 <SHA-256 of a public key>; no key is needed to receive.
        script = "5220" + hashlib.sha256(b"SMOL test key").hexdigest()
        address = node.decodescript(script)["address"]
        assert address.startswith("bcrt1z")
        assert_equal(node.validateaddress(address)["witness_version"], 2)
        self.generatetoaddress(node, 10, address)
        assert_equal(node.getblockcount(), 10)

        self.log.info("Older output types are refused")
        p2wpkh = "0014" + "11" * 20
        assert_raises_rpc_error(-1, "bad-txns-vout-not-mldsa",
                                self.generatetodescriptor, node, 1, descsum_create(f"raw({p2wpkh})"))
        assert_equal(node.getblockcount(), 10)

        self.log.info("-reindex keeps the chain")
        tip = node.getbestblockhash()
        self.restart_node(0, extra_args=["-mldsaonly", "-reindex"])
        self.wait_until(lambda: node.getblockcount() == 10)
        assert_equal(node.getbestblockhash(), tip)


if __name__ == '__main__':
    SmolMldsaTest(__file__).main()

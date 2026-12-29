#!/usr/bin/env python3
# Copyright (c) 2026 SMOL developers
# Distributed under the MIT software license, see the accompanying
# file COPYING or http://www.opensource.org/licenses/mit-license.php.
"""Test SMOL's block size limit of 20,000,000 bytes (serialized, witness included).

- A block of exactly 20,000,000 bytes is accepted and reaches a second node over the
  encrypted (v2) transport; one byte more is rejected.
- The block assembler never builds a block above the limit.
"""
from test_framework.blocktools import (
    add_witness_commitment,
    create_block,
    create_coinbase,
)
from test_framework.messages import (
    COutPoint,
    CTransaction,
    CTxIn,
    CTxInWitness,
    CTxOut,
)
from test_framework.script import (
    CScript,
    OP_0,
    OP_2,
    OP_2DROP,
    OP_TRUE,
    sha256,
)
from test_framework.test_framework import BitcoinTestFramework
from test_framework.util import assert_equal, assert_greater_than
from test_framework.wallet import MiniWallet

MAX_BLOCK_SIZE = 20_000_000


class SmolBlockSizeTest(BitcoinTestFramework):
    def set_test_params(self):
        self.num_nodes = 2
        self.extra_args = [["-acceptnonstdtxn=1", "-v2transport=1"]] * 2

    def setup_network(self):
        self.setup_nodes()
        self.connect_nodes(0, 1, peer_advertises_v2=True)

    def block_with(self, tx):
        node = self.nodes[0]
        tip = node.getblock(node.getbestblockhash())
        block = create_block(int(tip["hash"], 16), create_coinbase(tip["height"] + 1),
                             ntime=tip["time"] + 1, txlist=[tx])
        add_witness_commitment(block)
        block.solve()
        return block

    def test_consensus_limit(self):
        node = self.nodes[0]
        self.log.info("Create an output of an unused witness version, spendable with any witness")
        anyone = CScript([OP_2, bytes([1]) * 32])  # an all-zero program would evaluate to false
        funding = self.wallet.send_to(from_node=node, scriptPubKey=anyone, amount=100_000)
        self.generate(node, 1)

        def block_of_size(size):
            tx = CTransaction()
            tx.vin = [CTxIn(COutPoint(int(funding["txid"], 16), funding["sent_vout"]))]
            tx.vout = [CTxOut(90_000, anyone)]
            tx.wit.vtxinwit = [CTxInWitness()]
            padding = size - 1000
            for _ in range(2):  # second pass lands exactly on the requested size
                tx.wit.vtxinwit[0].scriptWitness.stack = [bytes(padding)]
                block = self.block_with(tx)
                padding += size - len(block.serialize())
            assert_equal(len(block.serialize()), size)
            # Far below the weight limit: only the size rule can reject it.
            assert_greater_than(3 * MAX_BLOCK_SIZE, block.get_weight())
            return block

        self.log.info("One byte above the limit is rejected")
        too_big = block_of_size(MAX_BLOCK_SIZE + 1)
        assert_equal(node.submitblock(too_big.serialize().hex()), "bad-blk-length")

        self.log.info("Exactly the limit is accepted and relayed over the v2 transport")
        full = block_of_size(MAX_BLOCK_SIZE)
        assert_equal(node.submitblock(full.serialize().hex()), None)
        assert_equal(node.getbestblockhash(), full.hash_hex)
        assert_equal(node.getblock(full.hash_hex)["size"], MAX_BLOCK_SIZE)
        self.sync_blocks()
        assert_equal(self.nodes[1].getbestblockhash(), full.hash_hex)
        assert_equal(node.getpeerinfo()[0]["transport_protocol_type"], "v2")

    def test_block_assembly(self):
        node = self.nodes[0]
        self.log.info("Fill the mempool with more than one block of large witnesses")
        witness_script = CScript([OP_2DROP] * 100 + [OP_TRUE])
        script_pubkey = CScript([OP_0, sha256(witness_script)])
        count = 210

        parent = self.wallet.create_self_transfer()["tx"]  # its fee stays well above the minimum
        value = parent.vout[0].nValue // count
        parent.vout = [CTxOut(value, script_pubkey) for _ in range(count)]
        self.wallet.sendrawtransaction(from_node=node, tx_hex=parent.serialize().hex())
        self.generate(node, 1)

        total = 0
        for index in range(count):
            tx = CTransaction()
            tx.vin = [CTxIn(COutPoint(parent.txid_int, index))]
            tx.vout = [CTxOut(value - 100_000, self.wallet.get_output_script())]
            tx.wit.vtxinwit = [CTxInWitness()]
            tx.wit.vtxinwit[0].scriptWitness.stack = [bytes(520)] * 200 + [witness_script]
            raw = tx.serialize()
            total += len(raw)
            node.sendrawtransaction(raw.hex())
        assert_greater_than(total, MAX_BLOCK_SIZE)

        template = node.getblocktemplate({"rules": ["segwit"]})
        assert_equal(template["sizelimit"], MAX_BLOCK_SIZE)
        assert_equal(template["weightlimit"], 4 * MAX_BLOCK_SIZE)
        assert_equal(template["sigoplimit"], 1_600_000)

        self.log.info("The mined block stays within the limit and the rest waits")
        block = node.getblock(self.generate(node, 1)[0])
        assert_greater_than(MAX_BLOCK_SIZE + 1, block["size"])
        assert_greater_than(block["size"], MAX_BLOCK_SIZE - 110_000)
        assert_greater_than(len(node.getrawmempool()), 0)
        self.generate(node, 1)
        assert_equal(node.getrawmempool(), [])

    def run_test(self):
        self.wallet = MiniWallet(self.nodes[0])
        self.test_consensus_limit()
        self.test_block_assembly()


if __name__ == '__main__':
    SmolBlockSizeTest(__file__).main()

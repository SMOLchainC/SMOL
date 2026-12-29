// Copyright (c) 2026 SMOL developers
// Distributed under the MIT software license, see the accompanying
// file COPYING or https://opensource.org/license/mit/.

#ifndef BITCOIN_CONSENSUS_MLDSA_H
#define BITCOIN_CONSENSUS_MLDSA_H

#include <primitives/transaction.h>
#include <script/script.h>

#include <algorithm>

/** SMOL: an output owned by an ML-DSA-65 key: witness version 2, SHA-256 of the key. */
inline bool IsMldsaOutput(const CScript& script)
{
    return script.size() == 34 && script[0] == OP_2 && script[1] == 32;
}

/** SMOL: whether every output of tx is an ML-DSA key hash or unspendable data. */
inline bool HasOnlyMldsaOrDataOutputs(const CTransaction& tx)
{
    return std::ranges::all_of(tx.vout, [](const CTxOut& out) {
        return IsMldsaOutput(out.scriptPubKey) || (!out.scriptPubKey.empty() && out.scriptPubKey[0] == OP_RETURN);
    });
}

#endif // BITCOIN_CONSENSUS_MLDSA_H

// Copyright (c) 2009-2010 Satoshi Nakamoto
// Copyright (c) 2009-present The Bitcoin Core developers
// Distributed under the MIT software license, see the accompanying
// file COPYING or http://www.opensource.org/licenses/mit-license.php.

#ifndef BITCOIN_CONSENSUS_AMOUNT_H
#define BITCOIN_CONSENSUS_AMOUNT_H

#include <cstdint>

/** Amount in the smallest unit (Can be negative) */
typedef int64_t CAmount;

/** The amount of smallest units in one SMOL (8 decimal places). */
inline constexpr CAmount COIN{100'000'000};

/** No amount larger than this (in smallest units) is valid.
 *
 * This is the maximum supply of SMOL: block rewards stop once it has been
 * issued. It is also a sanity check used by consensus-critical validation code,
 * so the exact value of MAX_MONEY is consensus critical.
 *
 * It is 8 x 10^17 smallest units: the sum of two amounts still fits in CAmount
 * (about 9.2 x 10^18), a product by more than 11 does not.
 * */
inline constexpr CAmount MAX_MONEY{8'000'000'000 * COIN};
inline bool MoneyRange(const CAmount& nValue) { return (nValue >= 0 && nValue <= MAX_MONEY); }

#endif // BITCOIN_CONSENSUS_AMOUNT_H

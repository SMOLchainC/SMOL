// Copyright (c) 2026 SMOL developers
// Distributed under the MIT software license, see the accompanying
// file COPYING or https://opensource.org/license/mit/.

#ifndef BITCOIN_CRYPTO_MLDSA65_H
#define BITCOIN_CRYPTO_MLDSA65_H

#include <cstddef>
#include <span>

/** ML-DSA-65 (FIPS 204), the signature scheme of SMOL, computed by mldsa-native. */
namespace mldsa65 {

inline constexpr size_t SEED_SIZE{32};
inline constexpr size_t PUBKEY_SIZE{1952};
inline constexpr size_t SECKEY_SIZE{4032};
inline constexpr size_t SIGNATURE_SIZE{3309};
inline constexpr size_t RND_SIZE{32};

/** Derive a key pair from a 32-byte seed. The same seed always gives the same keys. */
[[nodiscard]] bool KeyFromSeed(std::span<const std::byte, SEED_SIZE> seed,
                               std::span<std::byte, PUBKEY_SIZE> pubkey,
                               std::span<std::byte, SECKEY_SIZE> seckey);

/** Sign a message under a FIPS 204 context string of at most 255 bytes.
 *  `rnd` must be fresh randomness ("hedged" signing). */
[[nodiscard]] bool Sign(std::span<std::byte, SIGNATURE_SIZE> signature,
                        std::span<const std::byte> message,
                        std::span<const std::byte> context,
                        std::span<const std::byte, SECKEY_SIZE> seckey,
                        std::span<const std::byte, RND_SIZE> rnd);

/** Verify a signature over a message under a context string. */
[[nodiscard]] bool Verify(std::span<const std::byte> signature,
                          std::span<const std::byte> message,
                          std::span<const std::byte> context,
                          std::span<const std::byte> pubkey);

} // namespace mldsa65

#endif // BITCOIN_CRYPTO_MLDSA65_H

// Copyright (c) 2026 SMOL developers
// Distributed under the MIT software license, see the accompanying
// file COPYING or https://opensource.org/license/mit/.

#include <crypto/mldsa65.h>

// Built with MLD_CONFIG_PARAMETER_SET=65 and friends, see crypto/CMakeLists.txt.
#include "../mldsa-native/mldsa/mldsa_native.h"

#include <cstdint>

namespace mldsa65 {
namespace {
static_assert(SEED_SIZE == MLDSA_SEEDBYTES);
static_assert(PUBKEY_SIZE == MLDSA65_PUBLICKEYBYTES);
static_assert(SECKEY_SIZE == MLDSA65_SECRETKEYBYTES);
static_assert(SIGNATURE_SIZE == MLDSA65_BYTES);
static_assert(RND_SIZE == MLDSA_RNDBYTES);

constexpr size_t MAX_CONTEXT_SIZE{255};

const uint8_t* U8(const std::byte* ptr) { return reinterpret_cast<const uint8_t*>(ptr); }
uint8_t* U8(std::byte* ptr) { return reinterpret_cast<uint8_t*>(ptr); }
} // namespace

bool KeyFromSeed(std::span<const std::byte, SEED_SIZE> seed,
                 std::span<std::byte, PUBKEY_SIZE> pubkey,
                 std::span<std::byte, SECKEY_SIZE> seckey)
{
    return smol_mldsa_keypair_internal(U8(pubkey.data()), U8(seckey.data()), U8(seed.data())) == 0;
}

bool Sign(std::span<std::byte, SIGNATURE_SIZE> signature,
          std::span<const std::byte> message,
          std::span<const std::byte> context,
          std::span<const std::byte, SECKEY_SIZE> seckey,
          std::span<const std::byte, RND_SIZE> rnd)
{
    if (context.size() > MAX_CONTEXT_SIZE) return false;
    uint8_t prefix[MLD_DOMAIN_SEPARATION_MAX_BYTES];
    const size_t prefix_size{smol_mldsa_prepare_domain_separation_prefix(
        prefix, /*ph=*/nullptr, /*phlen=*/0, U8(context.data()), context.size(), MLD_PREHASH_NONE)};
    if (prefix_size == 0) return false;
    return smol_mldsa_signature_internal(U8(signature.data()), U8(message.data()), message.size(), prefix, prefix_size,
                                         U8(rnd.data()), U8(seckey.data()), /*externalmu=*/0) == 0;
}

bool Verify(std::span<const std::byte> signature,
            std::span<const std::byte> message,
            std::span<const std::byte> context,
            std::span<const std::byte> pubkey)
{
    if (signature.size() != SIGNATURE_SIZE || pubkey.size() != PUBKEY_SIZE || context.size() > MAX_CONTEXT_SIZE) return false;
    return smol_mldsa_verify(U8(signature.data()), U8(message.data()), message.size(), U8(context.data()), context.size(),
                             U8(pubkey.data())) == 0;
}

} // namespace mldsa65

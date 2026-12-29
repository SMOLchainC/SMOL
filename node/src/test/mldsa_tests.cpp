// Copyright (c) 2026 SMOL developers
// Distributed under the MIT software license, see the accompanying
// file COPYING or https://opensource.org/license/mit/.

#include <consensus/consensus.h>
#include <consensus/validation.h>
#include <crypto/mldsa65.h>
#include <crypto/sha256.h>
#include <kernel/chainparams.h>
#include <node/miner.h>
#include <primitives/transaction.h>
#include <script/interpreter.h>
#include <script/script.h>
#include <span.h>
#include <test/mldsa_vectors.h>
#include <test/util/mining.h>
#include <test/util/random.h>
#include <test/util/setup_common.h>
#include <uint256.h>
#include <util/strencodings.h>
#include <validation.h>

#include <boost/test/unit_test.hpp>

#include <cstddef>
#include <span>
#include <vector>

namespace {
struct MldsaKey {
    std::vector<std::byte> pubkey = std::vector<std::byte>(mldsa65::PUBKEY_SIZE);
    std::vector<std::byte> seckey = std::vector<std::byte>(mldsa65::SECKEY_SIZE);

    explicit MldsaKey(const std::vector<std::byte>& seed)
    {
        BOOST_REQUIRE(mldsa65::KeyFromSeed(std::span{seed}.first<mldsa65::SEED_SIZE>(),
                                           std::span{pubkey}.first<mldsa65::PUBKEY_SIZE>(),
                                           std::span{seckey}.first<mldsa65::SECKEY_SIZE>()));
    }

    std::vector<std::byte> Sign(std::span<const std::byte> message, std::span<const std::byte> context,
                                std::span<const std::byte> rnd) const
    {
        std::vector<std::byte> signature(mldsa65::SIGNATURE_SIZE);
        BOOST_REQUIRE(mldsa65::Sign(std::span{signature}.first<mldsa65::SIGNATURE_SIZE>(), message, context,
                                    std::span{seckey}.first<mldsa65::SECKEY_SIZE>(),
                                    rnd.first<mldsa65::RND_SIZE>()));
        return signature;
    }
};
} // namespace

BOOST_FIXTURE_TEST_SUITE(mldsa_tests, BasicTestingSetup)

// The reference values come from OpenSSL, an implementation independent from the one under test.
BOOST_AUTO_TEST_CASE(mldsa65_matches_openssl)
{
    const MldsaKey keys{ParseHex<std::byte>(mldsa_vectors::SEED)};
    uint256 pubkey_hash;
    CSHA256().Write(UCharCast(keys.pubkey.data()), keys.pubkey.size()).Finalize(pubkey_hash.begin());
    BOOST_CHECK_EQUAL(HexStr(pubkey_hash), mldsa_vectors::PUBKEY_SHA256);

    const auto message{ParseHex<std::byte>(mldsa_vectors::MESSAGE)};
    const auto context{ParseHex<std::byte>(mldsa_vectors::CONTEXT)};
    const auto signature{ParseHex<std::byte>(mldsa_vectors::SIGNATURE)};
    BOOST_CHECK(mldsa65::Verify(signature, message, context, keys.pubkey));
    BOOST_CHECK(!mldsa65::Verify(signature, message, {}, keys.pubkey));
}

BOOST_AUTO_TEST_CASE(mldsa65_sign_and_verify)
{
    const MldsaKey keys{m_rng.randbytes<std::byte>(mldsa65::SEED_SIZE)};
    const auto message{m_rng.randbytes<std::byte>(100)};
    const auto context{m_rng.randbytes<std::byte>(20)};
    const auto signature{keys.Sign(message, context, m_rng.randbytes<std::byte>(mldsa65::RND_SIZE))};
    BOOST_CHECK(mldsa65::Verify(signature, message, context, keys.pubkey));

    // Fresh randomness gives another signature, just as valid.
    const auto other{keys.Sign(message, context, m_rng.randbytes<std::byte>(mldsa65::RND_SIZE))};
    BOOST_CHECK(other != signature);
    BOOST_CHECK(mldsa65::Verify(other, message, context, keys.pubkey));

    // One flipped bit anywhere makes the verification fail.
    const auto flipped{[&](std::vector<std::byte> data) {
        data[m_rng.randrange(data.size())] ^= std::byte{1};
        return data;
    }};
    for (int i{0}; i < 20; ++i) {
        BOOST_CHECK(!mldsa65::Verify(flipped(signature), message, context, keys.pubkey));
        BOOST_CHECK(!mldsa65::Verify(signature, flipped(message), context, keys.pubkey));
        BOOST_CHECK(!mldsa65::Verify(signature, message, flipped(context), keys.pubkey));
        BOOST_CHECK(!mldsa65::Verify(signature, message, context, flipped(keys.pubkey)));
    }

    // Wrong sizes are refused.
    auto truncated{signature};
    truncated.pop_back();
    BOOST_CHECK(!mldsa65::Verify(truncated, message, context, keys.pubkey));
    const std::vector<std::byte> too_long_context(256);
    BOOST_CHECK(!mldsa65::Verify(signature, message, too_long_context, keys.pubkey));
}

BOOST_AUTO_TEST_SUITE_END()

namespace {
/** A local test chain applying the rules of the SMOL networks. */
struct MldsaChainSetup : public TestingSetup {
    MldsaChainSetup() : TestingSetup{ChainType::REGTEST, {.extra_args = {"-mldsaonly"}}} {}

    std::vector<unsigned char> Bytes(const std::vector<std::byte>& data) const
    {
        return {UCharCast(data.data()), UCharCast(data.data()) + data.size()};
    }

    /** The output only this key can spend. */
    CScript Owner(const MldsaKey& keys) const
    {
        uint256 hash;
        CSHA256().Write(UCharCast(keys.pubkey.data()), keys.pubkey.size()).Finalize(hash.begin());
        return CScript{} << OP_2 << std::vector<unsigned char>{hash.begin(), hash.end()};
    }

    CTxOut Coin(const COutPoint& outpoint) const
    {
        return WITH_LOCK(::cs_main, return m_node.chainman->ActiveChainstate().CoinsTip().AccessCoin(outpoint).out);
    }

    /** A payment of the whole coin to `to`, less a fee, signed by `signer`. */
    CTransactionRef Spend(const COutPoint& outpoint, const CScript& to, const MldsaKey& signer)
    {
        const CTxOut spent{Coin(outpoint)};
        CMutableTransaction tx;
        tx.vin.emplace_back(outpoint);
        tx.vout.emplace_back(spent.nValue - 10'000, to);
        PrecomputedTransactionData txdata;
        txdata.Init(tx, {spent}, /*force=*/true);
        uint256 sighash;
        BOOST_REQUIRE(SignatureHashMldsa(sighash, tx, 0, txdata, MissingDataBehavior::FAIL));
        const auto signature{signer.Sign(std::as_bytes(std::span{sighash.begin(), sighash.size()}),
                                         std::as_bytes(std::span{MLDSA_CONTEXT}),
                                         m_rng.randbytes<std::byte>(mldsa65::RND_SIZE))};
        tx.vin[0].scriptWitness = CScriptWitness{{Bytes(signature), Bytes(signer.pubkey)}};
        return MakeTransactionRef(tx);
    }

    MempoolAcceptResult Submit(const CTransactionRef& tx)
    {
        return WITH_LOCK(::cs_main, return m_node.chainman->ProcessTransaction(tx));
    }

    std::string Refusal(const CTransactionRef& tx)
    {
        const auto result{Submit(tx)};
        BOOST_CHECK(result.m_result_type == MempoolAcceptResult::ResultType::INVALID);
        return result.m_state.GetRejectReason();
    }

    std::string BlockRefusal(CBlock& block)
    {
        node::RegenerateCommitments(block, *m_node.chainman);
        LOCK(::cs_main);
        return TestBlockValidity(m_node.chainman->ActiveChainstate(), block, /*check_pow=*/false, /*check_merkle_root=*/false).GetRejectReason();
    }
};
} // namespace

BOOST_FIXTURE_TEST_SUITE(mldsa_chain_tests, MldsaChainSetup)

BOOST_AUTO_TEST_CASE(only_mldsa_can_be_paid_and_spent)
{
    BOOST_CHECK(CChainParams::Main({})->GetConsensus().smol_mldsa_only);
    BOOST_CHECK(m_node.chainman->GetConsensus().smol_mldsa_only);

    const MldsaKey alice{ParseHex<std::byte>(mldsa_vectors::SEED)};
    const MldsaKey bob{m_rng.randbytes<std::byte>(mldsa65::SEED_SIZE)};
    const CScript old_type{CScript{} << OP_0 << std::vector<unsigned char>(20, 1)}; // ECDSA key hash

    // Mine until the first rewards can be spent.
    std::vector<COutPoint> rewards;
    for (int i{0}; i < COINBASE_MATURITY + 2; ++i) {
        rewards.push_back(MineBlock(m_node, {.coinbase_output_script = Owner(alice)}));
        BOOST_REQUIRE(!rewards.back().IsNull());
    }

    // An ML-DSA payment is accepted, then mined.
    const auto payment{Spend(rewards[0], Owner(bob), alice)};
    const auto accepted{Submit(payment)};
    BOOST_CHECK_MESSAGE(accepted.m_result_type == MempoolAcceptResult::ResultType::VALID, accepted.m_state.ToString());
    BOOST_CHECK(!MineBlock(m_node, {.coinbase_output_script = Owner(alice)}).IsNull());
    BOOST_CHECK(Coin(rewards[0]).IsNull());
    BOOST_CHECK(Coin(COutPoint{payment->GetHash(), 0}).scriptPubKey == Owner(bob));

    // A payment to an output of an older type is refused, in the mempool and in a block.
    const auto to_old_type{Spend(rewards[1], old_type, alice)};
    BOOST_CHECK_EQUAL(Refusal(to_old_type), "bad-txns-vout-not-mldsa");
    auto block{PrepareBlock(m_node, {.coinbase_output_script = Owner(alice)})};
    block->vtx.push_back(to_old_type);
    BOOST_CHECK_EQUAL(BlockRefusal(*block), "bad-txns-vout-not-mldsa");

    // So is a reward paid to such an output.
    block = PrepareBlock(m_node, {.coinbase_output_script = Owner(alice)});
    CMutableTransaction coinbase{*block->vtx[0]};
    coinbase.vout[0].scriptPubKey = old_type;
    block->vtx[0] = MakeTransactionRef(coinbase);
    BOOST_CHECK_EQUAL(BlockRefusal(*block), "bad-txns-vout-not-mldsa");

    // A damaged signature and another key do not spend the coin.
    CMutableTransaction tampered{*Spend(rewards[1], Owner(bob), alice)};
    std::vector<std::vector<unsigned char>> stack;
    for (const auto& item : tampered.vin[0].scriptWitness) stack.emplace_back(item.begin(), item.end());
    stack[0][100] ^= 1;
    tampered.vin[0].scriptWitness = CScriptWitness{stack};
    BOOST_CHECK(Refusal(MakeTransactionRef(tampered)).find("Invalid ML-DSA signature") != std::string::npos);
    BOOST_CHECK(Refusal(Spend(rewards[1], Owner(bob), bob)).find("Witness program hash mismatch") != std::string::npos);

    // A signature covers the outputs: changing the destination breaks it.
    CMutableTransaction redirected{*Spend(rewards[1], Owner(bob), alice)};
    redirected.vout[0].scriptPubKey = Owner(alice);
    BOOST_CHECK(Refusal(MakeTransactionRef(redirected)).find("Invalid ML-DSA signature") != std::string::npos);

    // Blocks follow the same rules: a miner cannot take someone else's coin.
    const auto in_block{[&](const CTransactionRef& tx) {
        auto candidate{PrepareBlock(m_node, {.coinbase_output_script = Owner(alice)})};
        candidate->vtx.push_back(tx);
        return BlockRefusal(*candidate);
    }};
    BOOST_CHECK(in_block(MakeTransactionRef(tampered)).find("Invalid ML-DSA signature") != std::string::npos);
    BOOST_CHECK(in_block(Spend(rewards[1], Owner(bob), bob)).find("Witness program hash mismatch") != std::string::npos);
    BOOST_CHECK(in_block(MakeTransactionRef(redirected)).find("Invalid ML-DSA signature") != std::string::npos);
    // The owner's own payment of that coin passes.
    BOOST_CHECK_EQUAL(in_block(Spend(rewards[1], Owner(bob), alice)), "");
}

BOOST_AUTO_TEST_SUITE_END()

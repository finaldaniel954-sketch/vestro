/// Seed prefix for vault state PDA
pub const VAULT_SEED: &[u8] = b"vault";

/// Seed prefix for vault's USDC escrow token account PDA
pub const VAULT_ESCROW_SEED: &[u8] = b"vault-escrow";

/// Seed prefix for Vestro's fee collection account PDA
pub const VESTRO_FEE_SEED: &[u8] = b"vestro-fee";

// ── Fee tiers (USDC has 6 decimals) ──────────────────────────────────────────

/// 25 USDC flat fee — vaults under 10,000 USDC
pub const FEE_TIER_1_AMOUNT: u64 = 25_000_000;
/// 50 USDC flat fee — vaults 10,000–99,999 USDC
pub const FEE_TIER_2_AMOUNT: u64 = 50_000_000;
/// 100 USDC flat fee — vaults 100,000–499,999 USDC
pub const FEE_TIER_3_AMOUNT: u64 = 100_000_000;
/// 150 USDC flat fee — vaults 500,000–999,999 USDC
pub const FEE_TIER_4_AMOUNT: u64 = 150_000_000;

/// Threshold between tier 1 and tier 2 (10,000 USDC)
pub const TIER_1_CEILING: u64 = 10_000_000_000;
/// Threshold between tier 2 and tier 3 (100,000 USDC)
pub const TIER_2_CEILING: u64 = 100_000_000_000;
/// Threshold between tier 3 and tier 4 (500,000 USDC)
pub const TIER_3_CEILING: u64 = 500_000_000_000;
/// Threshold between tier 4 and enterprise pricing (1,000,000 USDC)
pub const TIER_4_CEILING: u64 = 1_000_000_000_000;

// ── Vault configuration ───────────────────────────────────────────────────────

/// Maximum byte length for the encrypted metadata blob stored on-chain
pub const MAX_ENCRYPTED_METADATA_LEN: usize = 4096;

/// Minimum vault amount: 100 USDC (prevents dust vaults)
pub const MIN_VAULT_AMOUNT: u64 = 100_000_000;

// ── Vestro resolver ───────────────────────────────────────────────────────────
//
// The resolver is a Vestro-controlled keypair used as the conditional 3rd signer.
// It can only co-sign a release together with one of the two vault parties:
//   - Lost key recovery (after identity verification + waiting period)
//   - Court order execution (after off-chain verification)
//   - Mutual opt-in to Vestro arbitration
//
// IMPORTANT: Replace this with the real Vestro resolver pubkey before mainnet.
// Generate with: solana-keygen new --outfile vestro-resolver.json
pub const VESTRO_RESOLVER_PUBKEY: &str =
    "VstRsLvr111111111111111111111111111111111111";

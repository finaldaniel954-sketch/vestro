use anchor_lang::prelude::*;

#[error_code]
pub enum VestroError {
    // ── Authorization ─────────────────────────────────────────────────────────
    #[msg("Signer is not the vault depositor")]
    NotDepositor,

    #[msg("Signer is not the vault beneficiary")]
    NotBeneficiary,

    #[msg("Signer is not the Vestro resolver")]
    NotResolver,

    #[msg("Signer is not a party to this vault")]
    NotAParty,

    #[msg("Co-signer must be the depositor or beneficiary")]
    InvalidCoSigner,

    // ── State transitions ─────────────────────────────────────────────────────
    #[msg("Vault must be in Created state for this action")]
    VaultNotCreated,

    #[msg("Vault must be in Active state for this action")]
    VaultNotActive,

    #[msg("Vault must be in ReleaseRequested state for this action")]
    VaultNotReleaseRequested,

    #[msg("Vault must be in Disputed state for resolver release")]
    VaultNotDisputed,

    #[msg("Vault is already closed")]
    VaultAlreadyClosed,

    #[msg("Vault is already in dispute")]
    VaultAlreadyDisputed,

    // ── Deposit ───────────────────────────────────────────────────────────────
    #[msg("Deposit amount does not match the vault's configured amount")]
    DepositAmountMismatch,

    #[msg("Vault amount is below the minimum (100 USDC)")]
    AmountTooSmall,

    #[msg("Vault amount exceeds enterprise tier — contact Vestro for custom pricing")]
    AmountExceedsEnterpriseTier,

    // ── Release ───────────────────────────────────────────────────────────────
    #[msg("Release can only be requested by the beneficiary")]
    OnlyBeneficiaryCanRequestRelease,

    #[msg("Release must be approved by the depositor")]
    OnlyDepositorCanApproveRelease,

    // ── Yield ─────────────────────────────────────────────────────────────────
    #[msg("Yield split basis points must not exceed 10,000")]
    InvalidYieldSplitBps,

    // ── Metadata ──────────────────────────────────────────────────────────────
    #[msg("Encrypted metadata exceeds maximum length (4,096 bytes)")]
    MetadataTooLong,

    #[msg("Metadata hash must be exactly 32 bytes (SHA-256)")]
    InvalidMetadataHash,

    // ── Arithmetic ────────────────────────────────────────────────────────────
    #[msg("Arithmetic overflow in fee or yield calculation")]
    ArithmeticOverflow,
}

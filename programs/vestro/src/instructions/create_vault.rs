use anchor_lang::prelude::*;

use crate::{
    constants::*,
    errors::VestroError,
    state::{VaultLifecycle, VaultState, YieldAllocation},
};

// ── Instruction: create_vault ─────────────────────────────────────────────────

/// Creates a new Vestro vault on-chain.
///
/// Called by the service provider (beneficiary) who sets the engagement terms
/// and invites the client (depositor) to fund the vault.
///
/// The vault is in `Created` state after this instruction — no funds are locked yet.
/// The client deposits separately via `deposit`.
pub fn handler(ctx: Context<CreateVault>, params: CreateVaultParams) -> Result<()> {
    // Validate encrypted metadata length
    require!(
        params.encrypted_metadata.len() <= MAX_ENCRYPTED_METADATA_LEN,
        VestroError::MetadataTooLong
    );

    // Validate metadata hash is exactly 32 bytes
    require!(
        params.metadata_hash.len() == 32,
        VestroError::InvalidMetadataHash
    );

    // Validate vault amount is above minimum
    require!(
        params.amount >= MIN_VAULT_AMOUNT,
        VestroError::AmountTooSmall
    );

    // Validate vault amount is below enterprise tier (which requires custom pricing)
    require!(
        params.amount < TIER_4_CEILING,
        VestroError::AmountExceedsEnterpriseTier
    );

    // Validate yield split basis points if applicable
    if let YieldAllocation::Split { depositor_bps } = params.yield_allocation {
        require!(depositor_bps <= 10_000, VestroError::InvalidYieldSplitBps);
    }

    // Calculate the Vestro flat fee for this vault size
    let vestro_fee = calculate_fee(params.amount)?;

    // Unpack the metadata hash
    let mut metadata_hash = [0u8; 32];
    metadata_hash.copy_from_slice(&params.metadata_hash);

    let vault = &mut ctx.accounts.vault_state;
    let clock = Clock::get()?;

    vault.creator = ctx.accounts.creator.key();
    vault.depositor = params.depositor;
    vault.beneficiary = ctx.accounts.creator.key(); // creator is the beneficiary
    vault.resolver = params.resolver;
    vault.amount = params.amount;
    vault.yield_allocation = params.yield_allocation;
    vault.lifecycle = VaultLifecycle::Created;
    vault.encrypted_metadata = params.encrypted_metadata;
    vault.metadata_hash = metadata_hash;
    vault.vault_id = params.vault_id;
    vault.created_at = clock.unix_timestamp;
    vault.deposited_at = None;
    vault.release_requested_at = None;
    vault.closed_at = None;
    vault.dispute_declared_by = None;
    vault.resolver_trigger = None;
    vault.vestro_fee = vestro_fee;
    vault.bump = ctx.bumps.vault_state;

    emit!(VaultCreated {
        vault: vault.key(),
        creator: vault.creator,
        depositor: vault.depositor,
        beneficiary: vault.beneficiary,
        amount: vault.amount,
        vestro_fee,
        vault_id: params.vault_id,
        timestamp: clock.unix_timestamp,
    });

    Ok(())
}

/// Calculates the Vestro flat fee based on vault size.
pub fn calculate_fee(amount: u64) -> Result<u64> {
    let fee = if amount < TIER_1_CEILING {
        FEE_TIER_1_AMOUNT
    } else if amount < TIER_2_CEILING {
        FEE_TIER_2_AMOUNT
    } else if amount < TIER_3_CEILING {
        FEE_TIER_3_AMOUNT
    } else {
        FEE_TIER_4_AMOUNT
    };
    Ok(fee)
}

// ── Params ────────────────────────────────────────────────────────────────────

#[derive(AnchorSerialize, AnchorDeserialize)]
pub struct CreateVaultParams {
    /// Monotonic ID — used as PDA seed. Allows creator to have multiple vaults.
    pub vault_id: u64,
    /// The client who will deposit funds into this vault.
    pub depositor: Pubkey,
    /// The Vestro resolver pubkey (fetched from Vestro's published key).
    pub resolver: Pubkey,
    /// Amount in USDC lamports (1 USDC = 1_000_000 lamports).
    pub amount: u64,
    /// Who receives the accrued yield on vault close.
    pub yield_allocation: YieldAllocation,
    /// Encrypted vault metadata (terms, conditions, engagement description).
    /// Encrypted client-side via ECDH. On-chain: ciphertext only.
    pub encrypted_metadata: Vec<u8>,
    /// SHA-256 hash of the plaintext metadata. 32 bytes exactly.
    pub metadata_hash: Vec<u8>,
}

// ── Accounts ──────────────────────────────────────────────────────────────────

#[derive(Accounts)]
#[instruction(params: CreateVaultParams)]
pub struct CreateVault<'info> {
    /// The service provider / beneficiary who creates the vault.
    #[account(mut)]
    pub creator: Signer<'info>,

    /// The vault state PDA.
    /// Seeds: [VAULT_SEED, creator.key(), vault_id.to_le_bytes()]
    #[account(
        init,
        payer = creator,
        space = VaultState::SPACE,
        seeds = [
            VAULT_SEED,
            creator.key().as_ref(),
            &params.vault_id.to_le_bytes(),
        ],
        bump
    )]
    pub vault_state: Account<'info, VaultState>,

    pub system_program: Program<'info, System>,
}

// ── Events ────────────────────────────────────────────────────────────────────

#[event]
pub struct VaultCreated {
    pub vault: Pubkey,
    pub creator: Pubkey,
    pub depositor: Pubkey,
    pub beneficiary: Pubkey,
    pub amount: u64,
    pub vestro_fee: u64,
    pub vault_id: u64,
    pub timestamp: i64,
}

use anchor_lang::prelude::*;

use crate::{
    constants::*,
    errors::VestroError,
    state::{VaultLifecycle, VaultState},
};

// ── Instruction: request_release ─────────────────────────────────────────────

/// The beneficiary (service provider) signals that the engagement is complete
/// and requests release of the vault funds.
///
/// This does NOT move funds. It transitions the vault to `ReleaseRequested`
/// and creates an on-chain record of the request timestamp. The depositor
/// must then call `approve_release` to complete the transfer.
///
/// Yield continues to accrue while the vault is in ReleaseRequested state.
pub fn handler(ctx: Context<RequestRelease>) -> Result<()> {
    let vault = &ctx.accounts.vault_state;

    // Only the beneficiary can request release
    require!(
        ctx.accounts.beneficiary.key() == vault.beneficiary,
        VestroError::NotBeneficiary
    );

    // Vault must be Active (funded and earning yield)
    require!(
        vault.lifecycle == VaultLifecycle::Active,
        VestroError::VaultNotActive
    );

    let vault = &mut ctx.accounts.vault_state;
    let clock = Clock::get()?;
    vault.lifecycle = VaultLifecycle::ReleaseRequested;
    vault.release_requested_at = Some(clock.unix_timestamp);

    emit!(ReleaseRequested {
        vault: vault.key(),
        requested_by: vault.beneficiary,
        timestamp: clock.unix_timestamp,
    });

    Ok(())
}

// ── Accounts ──────────────────────────────────────────────────────────────────

#[derive(Accounts)]
pub struct RequestRelease<'info> {
    /// The beneficiary requesting release.
    pub beneficiary: Signer<'info>,

    #[account(
        mut,
        seeds = [
            VAULT_SEED,
            vault_state.creator.as_ref(),
            &vault_state.vault_id.to_le_bytes(),
        ],
        bump = vault_state.bump,
    )]
    pub vault_state: Account<'info, VaultState>,
}

// ── Events ────────────────────────────────────────────────────────────────────

#[event]
pub struct ReleaseRequested {
    pub vault: Pubkey,
    pub requested_by: Pubkey,
    pub timestamp: i64,
}

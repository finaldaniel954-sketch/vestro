use anchor_lang::prelude::*;

use crate::{
    constants::*,
    errors::VestroError,
    state::{VaultLifecycle, VaultState},
};

// ── Instruction: cancel ───────────────────────────────────────────────────────

/// Either party can cancel a vault that is still in Created state (before deposit).
///
/// Once the vault is Active (funded), cancellation is not available.
/// The dispute pathway handles funded vaults where parties cannot agree.
///
/// Closing the vault account returns the rent lamports to the creator.
pub fn handler(ctx: Context<Cancel>) -> Result<()> {
    let vault = &ctx.accounts.vault_state;
    let caller = ctx.accounts.caller.key();

    // Caller must be a party to this vault
    require!(
        caller == vault.depositor || caller == vault.beneficiary,
        VestroError::NotAParty
    );

    // Can only cancel before funding
    require!(
        vault.lifecycle == VaultLifecycle::Created,
        VestroError::VaultNotCreated
    );

    let clock = Clock::get()?;

    emit!(VaultCancelled {
        vault: ctx.accounts.vault_state.key(),
        cancelled_by: caller,
        timestamp: clock.unix_timestamp,
    });

    // Vault account is closed via the `close` constraint on the account below,
    // which returns rent lamports to the creator.
    Ok(())
}

// ── Accounts ──────────────────────────────────────────────────────────────────

#[derive(Accounts)]
pub struct Cancel<'info> {
    /// Either the depositor or the beneficiary.
    pub caller: Signer<'info>,

    /// Creator receives the rent lamports when vault is closed.
    /// CHECK: we only transfer lamports here, no data written.
    #[account(mut)]
    pub creator: SystemAccount<'info>,

    #[account(
        mut,
        close = creator,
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
pub struct VaultCancelled {
    pub vault: Pubkey,
    pub cancelled_by: Pubkey,
    pub timestamp: i64,
}

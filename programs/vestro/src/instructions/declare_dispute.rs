use anchor_lang::prelude::*;

use crate::{
    constants::*,
    errors::VestroError,
    state::{VaultLifecycle, VaultState},
};

// ── Instruction: declare_dispute ─────────────────────────────────────────────

/// Either party (depositor or beneficiary) can declare a dispute on an Active
/// or ReleaseRequested vault.
///
/// On execution:
///   - Vault transitions to Disputed
///   - Dispute is recorded on-chain with the declaring party's pubkey and timestamp
///   - Funds remain locked — nothing moves
///   - Only a resolver_release (Vestro resolver + one party) can release from here
///
/// The on-chain event serves as immutable timestamped evidence that a dispute
/// was raised — useful for arbitration proceedings.
pub fn handler(ctx: Context<DeclareDispute>) -> Result<()> {
    let vault = &ctx.accounts.vault_state;
    let caller = ctx.accounts.caller.key();

    // Caller must be a party to this vault
    require!(
        caller == vault.depositor || caller == vault.beneficiary,
        VestroError::NotAParty
    );

    // Can only dispute an Active or ReleaseRequested vault
    require!(
        vault.lifecycle == VaultLifecycle::Active
            || vault.lifecycle == VaultLifecycle::ReleaseRequested,
        VestroError::VaultAlreadyClosed
    );

    // Cannot re-dispute
    require!(
        vault.lifecycle != VaultLifecycle::Disputed,
        VestroError::VaultAlreadyDisputed
    );

    let vault = &mut ctx.accounts.vault_state;
    let clock = Clock::get()?;
    vault.lifecycle = VaultLifecycle::Disputed;
    vault.dispute_declared_by = Some(caller);

    emit!(DisputeDeclared {
        vault: vault.key(),
        declared_by: caller,
        timestamp: clock.unix_timestamp,
    });

    Ok(())
}

// ── Accounts ──────────────────────────────────────────────────────────────────

#[derive(Accounts)]
pub struct DeclareDispute<'info> {
    /// Either the depositor or the beneficiary.
    pub caller: Signer<'info>,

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
pub struct DisputeDeclared {
    pub vault: Pubkey,
    pub declared_by: Pubkey,
    pub timestamp: i64,
}

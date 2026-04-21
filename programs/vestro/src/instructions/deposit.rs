use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};

use crate::{
    constants::*,
    errors::VestroError,
    state::{VaultLifecycle, VaultState},
};

// ── Instruction: deposit ──────────────────────────────────────────────────────

/// The client (depositor) funds the vault with USDC.
///
/// After this instruction:
/// - USDC is locked in the vault escrow token account
/// - Vault transitions from Created → Active
/// - Yield begins accruing (via Kamino — see note below)
///
/// KAMINO INTEGRATION NOTE:
/// The current implementation transfers USDC into the vault escrow token account
/// and holds it there. The Kamino CPI (deploying to Kamino's lending market to
/// begin yield accrual) should be wired in here after this transfer.
///
/// Pattern:
///   1. Transfer USDC from depositor → vault escrow (done below)
///   2. CPI into Kamino: deposit vault escrow USDC → receive kUSDC
///   3. Store kUSDC balance in vault_state.kamino_position (add field to VaultState)
///   4. On release, CPI into Kamino: withdraw kUSDC → USDC + yield
///
/// Kamino devnet program: KLend2g3cP87fffoy8q1mQqGKjrL9iPdsf68pFCpFwXU
/// Reference: https://github.com/Kamino-Finance/klend-sdk
pub fn handler(ctx: Context<Deposit>) -> Result<()> {
    let vault = &ctx.accounts.vault_state;

    // Only the designated depositor can fund this vault
    require!(
        ctx.accounts.depositor.key() == vault.depositor,
        VestroError::NotDepositor
    );

    // Vault must be in Created state (not yet funded)
    require!(
        vault.lifecycle == VaultLifecycle::Created,
        VestroError::VaultNotCreated
    );

    // Transfer USDC from depositor's token account → vault escrow
    let transfer_cpi = CpiContext::new(
        ctx.accounts.token_program.to_account_info(),
        Transfer {
            from: ctx.accounts.depositor_token_account.to_account_info(),
            to: ctx.accounts.vault_escrow.to_account_info(),
            authority: ctx.accounts.depositor.to_account_info(),
        },
    );
    token::transfer(transfer_cpi, vault.amount)?;

    // TODO: CPI into Kamino to begin yield accrual
    // See instruction-level comment above for the pattern.

    // Transition vault to Active
    let vault = &mut ctx.accounts.vault_state;
    let clock = Clock::get()?;
    vault.lifecycle = VaultLifecycle::Active;
    vault.deposited_at = Some(clock.unix_timestamp);

    emit!(VaultDeposited {
        vault: vault.key(),
        depositor: vault.depositor,
        amount: vault.amount,
        timestamp: clock.unix_timestamp,
    });

    Ok(())
}

// ── Accounts ──────────────────────────────────────────────────────────────────

#[derive(Accounts)]
pub struct Deposit<'info> {
    /// The client who is depositing into this vault.
    #[account(mut)]
    pub depositor: Signer<'info>,

    /// The vault state — must be in Created state.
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

    /// The depositor's USDC token account. Funds are pulled from here.
    #[account(
        mut,
        constraint = depositor_token_account.owner == depositor.key(),
        constraint = depositor_token_account.amount >= vault_state.amount
    )]
    pub depositor_token_account: Account<'info, TokenAccount>,

    /// The vault's escrow token account (PDA-owned). USDC lands here.
    /// Created by the frontend before calling deposit, or via init_if_needed.
    #[account(
        mut,
        seeds = [VAULT_ESCROW_SEED, vault_state.key().as_ref()],
        bump
    )]
    pub vault_escrow: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
}

// ── Events ────────────────────────────────────────────────────────────────────

#[event]
pub struct VaultDeposited {
    pub vault: Pubkey,
    pub depositor: Pubkey,
    pub amount: u64,
    pub timestamp: i64,
}

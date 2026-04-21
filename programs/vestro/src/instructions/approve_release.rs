use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};

use crate::{
    constants::*,
    errors::VestroError,
    state::{VaultLifecycle, VaultState, YieldAllocation},
};

// ── Instruction: approve_release ─────────────────────────────────────────────

/// The depositor (client) approves the beneficiary's release request.
/// This is the normal 2-of-2 release path (no resolver involvement).
///
/// On execution:
///   1. Vestro fee is deducted from principal
///   2. Principal (minus fee) → beneficiary
///   3. Yield → allocated per vault's YieldAllocation setting
///   4. Fee → Vestro fee collection account
///   5. Vault transitions to Closed
///
/// KAMINO NOTE:
/// Before the token transfers below, you must first withdraw from Kamino:
///   - CPI into Kamino: redeem kUSDC → USDC + accrued yield
///   - The withdrawal lands in vault_escrow
///   - Then distribute from vault_escrow as shown below
/// The `accrued_yield` param should come from querying the kUSDC redemption value
/// minus the original principal. For devnet testing without Kamino, pass 0.
pub fn handler(ctx: Context<ApproveRelease>, accrued_yield: u64) -> Result<()> {
    let vault = &ctx.accounts.vault_state;

    // Only the depositor can approve the release
    require!(
        ctx.accounts.depositor.key() == vault.depositor,
        VestroError::NotDepositor
    );

    // Vault must be in ReleaseRequested state
    require!(
        vault.lifecycle == VaultLifecycle::ReleaseRequested,
        VestroError::VaultNotReleaseRequested
    );

    // Calculate distributions
    let principal = vault.amount;
    let vestro_fee = vault.vestro_fee;
    let principal_after_fee = principal
        .checked_sub(vestro_fee)
        .ok_or(VestroError::ArithmeticOverflow)?;

    let (yield_to_depositor, yield_to_beneficiary) =
        split_yield(vault.yield_allocation, accrued_yield)?;

    // Derive vault PDA signer seeds for CPI authority
    let vault_id_bytes = vault.vault_id.to_le_bytes();
    let seeds = &[
        VAULT_SEED,
        vault.creator.as_ref(),
        &vault_id_bytes,
        &[vault.bump],
    ];
    let signer_seeds = &[&seeds[..]];

    // TODO: CPI into Kamino to withdraw principal + yield before transfers below.
    // After withdrawal, vault_escrow holds: principal + accrued_yield

    // Transfer principal (minus fee) → beneficiary
    let total_to_beneficiary = principal_after_fee
        .checked_add(yield_to_beneficiary)
        .ok_or(VestroError::ArithmeticOverflow)?;

    if total_to_beneficiary > 0 {
        let cpi = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            Transfer {
                from: ctx.accounts.vault_escrow.to_account_info(),
                to: ctx.accounts.beneficiary_token_account.to_account_info(),
                authority: ctx.accounts.vault_state.to_account_info(),
            },
            signer_seeds,
        );
        token::transfer(cpi, total_to_beneficiary)?;
    }

    // Transfer yield (if any) → depositor
    if yield_to_depositor > 0 {
        let cpi = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            Transfer {
                from: ctx.accounts.vault_escrow.to_account_info(),
                to: ctx.accounts.depositor_token_account.to_account_info(),
                authority: ctx.accounts.vault_state.to_account_info(),
            },
            signer_seeds,
        );
        token::transfer(cpi, yield_to_depositor)?;
    }

    // Transfer Vestro fee → fee collection account
    if vestro_fee > 0 {
        let cpi = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            Transfer {
                from: ctx.accounts.vault_escrow.to_account_info(),
                to: ctx.accounts.vestro_fee_account.to_account_info(),
                authority: ctx.accounts.vault_state.to_account_info(),
            },
            signer_seeds,
        );
        token::transfer(cpi, vestro_fee)?;
    }

    // Close the vault
    let vault = &mut ctx.accounts.vault_state;
    let clock = Clock::get()?;
    vault.lifecycle = VaultLifecycle::Closed;
    vault.closed_at = Some(clock.unix_timestamp);

    emit!(VaultSettled {
        vault: vault.key(),
        principal_to_beneficiary: principal_after_fee,
        yield_to_depositor,
        yield_to_beneficiary,
        vestro_fee,
        accrued_yield,
        timestamp: clock.unix_timestamp,
        resolver_triggered: false,
    });

    Ok(())
}

/// Splits accrued yield according to the vault's YieldAllocation setting.
/// Returns (yield_to_depositor, yield_to_beneficiary).
pub fn split_yield(allocation: YieldAllocation, total_yield: u64) -> Result<(u64, u64)> {
    if total_yield == 0 {
        return Ok((0, 0));
    }
    match allocation {
        YieldAllocation::Depositor => Ok((total_yield, 0)),
        YieldAllocation::Beneficiary => Ok((0, total_yield)),
        YieldAllocation::Split { depositor_bps } => {
            let to_depositor = (total_yield as u128)
                .checked_mul(depositor_bps as u128)
                .ok_or(VestroError::ArithmeticOverflow)?
                .checked_div(10_000)
                .ok_or(VestroError::ArithmeticOverflow)? as u64;
            let to_beneficiary = total_yield
                .checked_sub(to_depositor)
                .ok_or(VestroError::ArithmeticOverflow)?;
            Ok((to_depositor, to_beneficiary))
        }
    }
}

// ── Accounts ──────────────────────────────────────────────────────────────────

#[derive(Accounts)]
pub struct ApproveRelease<'info> {
    /// The depositor (client) co-signing the release.
    pub depositor: Signer<'info>,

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

    /// Vault escrow — holds the principal (+ yield after Kamino withdrawal).
    #[account(
        mut,
        seeds = [VAULT_ESCROW_SEED, vault_state.key().as_ref()],
        bump
    )]
    pub vault_escrow: Account<'info, TokenAccount>,

    /// Beneficiary's USDC account. Receives principal minus fee.
    #[account(mut, constraint = beneficiary_token_account.owner == vault_state.beneficiary)]
    pub beneficiary_token_account: Account<'info, TokenAccount>,

    /// Depositor's USDC account. Receives yield (if allocation is Depositor or Split).
    #[account(mut, constraint = depositor_token_account.owner == vault_state.depositor)]
    pub depositor_token_account: Account<'info, TokenAccount>,

    /// Vestro fee collection token account.
    #[account(
        mut,
        seeds = [VESTRO_FEE_SEED],
        bump
    )]
    pub vestro_fee_account: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
}

// ── Events ────────────────────────────────────────────────────────────────────

#[event]
pub struct VaultSettled {
    pub vault: Pubkey,
    pub principal_to_beneficiary: u64,
    pub yield_to_depositor: u64,
    pub yield_to_beneficiary: u64,
    pub vestro_fee: u64,
    pub accrued_yield: u64,
    pub timestamp: i64,
    pub resolver_triggered: bool,
}

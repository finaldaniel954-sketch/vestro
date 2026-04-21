use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};

use crate::{
    constants::*,
    errors::VestroError,
    instructions::approve_release::{split_yield, VaultSettled},
    state::{ResolverTrigger, VaultLifecycle, VaultState},
};

// ── Instruction: resolver_release ────────────────────────────────────────────

/// The Vestro resolver (3rd key) co-signs a release together with one vault party.
///
/// This instruction is the on-chain enforcement of the conditional resolver mechanism.
/// It can ONLY be called when:
///   (a) The vault is in Disputed state, AND
///   (b) The Vestro resolver signs, AND
///   (c) One of the two vault parties co-signs
///
/// The resolver specifies:
///   - `trigger`: the reason the key is being exercised (for on-chain record)
///   - `release_to_beneficiary`: the fraction of principal to release to the beneficiary
///     (in basis points, e.g., 10_000 = full release to beneficiary; 0 = full return to depositor)
///
/// CRITICAL: The resolver CANNOT exercise this key unilaterally.
/// The co_signer account must be either the depositor or beneficiary, and must sign.
/// Vestro's off-chain verification (identity check, court order review, etc.) must
/// happen before submitting this transaction. The on-chain program enforces structure;
/// Vestro's policy enforces legitimacy.
pub fn handler(
    ctx: Context<ResolverRelease>,
    trigger: ResolverTrigger,
    release_to_beneficiary_bps: u16,
    accrued_yield: u64,
) -> Result<()> {
    let vault = &ctx.accounts.vault_state;

    // Resolver must be the Vestro-designated resolver key
    require!(
        ctx.accounts.resolver.key() == vault.resolver,
        VestroError::NotResolver
    );

    // Co-signer must be a party to this vault
    let co_signer = ctx.accounts.co_signer.key();
    require!(
        co_signer == vault.depositor || co_signer == vault.beneficiary,
        VestroError::InvalidCoSigner
    );

    // Vault must be in Disputed state for resolver to act
    require!(
        vault.lifecycle == VaultLifecycle::Disputed,
        VestroError::VaultNotDisputed
    );

    // Validate bps
    require!(
        release_to_beneficiary_bps <= 10_000,
        VestroError::InvalidYieldSplitBps
    );

    // Calculate distributions
    let principal = vault.amount;
    let vestro_fee = vault.vestro_fee;
    let principal_after_fee = principal
        .checked_sub(vestro_fee)
        .ok_or(VestroError::ArithmeticOverflow)?;

    let principal_to_beneficiary = (principal_after_fee as u128)
        .checked_mul(release_to_beneficiary_bps as u128)
        .ok_or(VestroError::ArithmeticOverflow)?
        .checked_div(10_000)
        .ok_or(VestroError::ArithmeticOverflow)? as u64;

    let principal_to_depositor = principal_after_fee
        .checked_sub(principal_to_beneficiary)
        .ok_or(VestroError::ArithmeticOverflow)?;

    // Yield is split according to vault's original yield_allocation setting
    let (yield_to_depositor, yield_to_beneficiary) =
        split_yield(vault.yield_allocation, accrued_yield)?;

    // PDA signer for CPI
    let vault_id_bytes = vault.vault_id.to_le_bytes();
    let seeds = &[
        VAULT_SEED,
        vault.creator.as_ref(),
        &vault_id_bytes,
        &[vault.bump],
    ];
    let signer_seeds = &[&seeds[..]];

    // TODO: CPI into Kamino to withdraw before transfers

    // Transfer to beneficiary
    let to_beneficiary = principal_to_beneficiary
        .checked_add(yield_to_beneficiary)
        .ok_or(VestroError::ArithmeticOverflow)?;
    if to_beneficiary > 0 {
        let cpi = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            Transfer {
                from: ctx.accounts.vault_escrow.to_account_info(),
                to: ctx.accounts.beneficiary_token_account.to_account_info(),
                authority: ctx.accounts.vault_state.to_account_info(),
            },
            signer_seeds,
        );
        token::transfer(cpi, to_beneficiary)?;
    }

    // Transfer to depositor
    let to_depositor = principal_to_depositor
        .checked_add(yield_to_depositor)
        .ok_or(VestroError::ArithmeticOverflow)?;
    if to_depositor > 0 {
        let cpi = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            Transfer {
                from: ctx.accounts.vault_escrow.to_account_info(),
                to: ctx.accounts.depositor_token_account.to_account_info(),
                authority: ctx.accounts.vault_state.to_account_info(),
            },
            signer_seeds,
        );
        token::transfer(cpi, to_depositor)?;
    }

    // Vestro fee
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

    // Close vault and record resolver trigger
    let vault = &mut ctx.accounts.vault_state;
    let clock = Clock::get()?;
    vault.lifecycle = VaultLifecycle::Closed;
    vault.closed_at = Some(clock.unix_timestamp);
    vault.resolver_trigger = Some(trigger);

    emit!(VaultSettled {
        vault: vault.key(),
        principal_to_beneficiary,
        yield_to_depositor,
        yield_to_beneficiary,
        vestro_fee,
        accrued_yield,
        timestamp: clock.unix_timestamp,
        resolver_triggered: true,
    });

    emit!(ResolverReleaseExecuted {
        vault: vault.key(),
        resolver: ctx.accounts.resolver.key(),
        co_signer,
        trigger,
        release_to_beneficiary_bps,
        timestamp: clock.unix_timestamp,
    });

    Ok(())
}

// ── Accounts ──────────────────────────────────────────────────────────────────

#[derive(Accounts)]
pub struct ResolverRelease<'info> {
    /// Vestro resolver key. Must match vault_state.resolver.
    pub resolver: Signer<'info>,

    /// One of the two vault parties. Must co-sign with the resolver.
    pub co_signer: Signer<'info>,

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

    #[account(
        mut,
        seeds = [VAULT_ESCROW_SEED, vault_state.key().as_ref()],
        bump
    )]
    pub vault_escrow: Account<'info, TokenAccount>,

    #[account(mut, constraint = beneficiary_token_account.owner == vault_state.beneficiary)]
    pub beneficiary_token_account: Account<'info, TokenAccount>,

    #[account(mut, constraint = depositor_token_account.owner == vault_state.depositor)]
    pub depositor_token_account: Account<'info, TokenAccount>,

    #[account(mut, seeds = [VESTRO_FEE_SEED], bump)]
    pub vestro_fee_account: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
}

// ── Events ────────────────────────────────────────────────────────────────────

#[event]
pub struct ResolverReleaseExecuted {
    pub vault: Pubkey,
    pub resolver: Pubkey,
    pub co_signer: Pubkey,
    pub trigger: ResolverTrigger,
    pub release_to_beneficiary_bps: u16,
    pub timestamp: i64,
}

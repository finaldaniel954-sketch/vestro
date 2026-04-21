use anchor_lang::prelude::*;

pub mod constants;
pub mod errors;
pub mod instructions;
pub mod state;

use instructions::{
    approve_release::*, cancel::*, create_vault::*, declare_dispute::*, deposit::*,
    request_release::*, resolver_release::*,
};
use state::ResolverTrigger;

// Replace with the actual program ID after `anchor build` generates it.
// Run: anchor keys list  →  copy the program ID here and into Anchor.toml
declare_id!("VestroProgram11111111111111111111111111111111");

#[program]
pub mod vestro {
    use super::*;

    /// Create a new vault. Called by the service provider (beneficiary).
    /// Vault is in Created state — client must call deposit() to fund it.
    pub fn create_vault(ctx: Context<CreateVault>, params: CreateVaultParams) -> Result<()> {
        instructions::create_vault::handler(ctx, params)
    }

    /// Client deposits USDC into the vault. Transitions Created → Active.
    /// Yield begins accruing (via Kamino integration — see deposit.rs).
    pub fn deposit(ctx: Context<Deposit>) -> Result<()> {
        instructions::deposit::handler(ctx)
    }

    /// Service provider signals engagement complete. Transitions Active → ReleaseRequested.
    /// Does not move funds. Depositor must call approve_release() to settle.
    pub fn request_release(ctx: Context<RequestRelease>) -> Result<()> {
        instructions::request_release::handler(ctx)
    }

    /// Client approves the release. Normal 2-of-2 path.
    /// Distributes principal + yield per vault settings. Charges Vestro flat fee.
    /// `accrued_yield`: the USDC yield earned (pass 0 on devnet without Kamino).
    pub fn approve_release(ctx: Context<ApproveRelease>, accrued_yield: u64) -> Result<()> {
        instructions::approve_release::handler(ctx, accrued_yield)
    }

    /// Either party declares a dispute. Transitions vault to Disputed.
    /// Funds remain locked. Only resolver_release() can settle from this state.
    pub fn declare_dispute(ctx: Context<DeclareDispute>) -> Result<()> {
        instructions::declare_dispute::handler(ctx)
    }

    /// Vestro resolver + one party co-sign a release on a Disputed vault.
    /// This is the conditional 3rd-key mechanism.
    /// `trigger`: the reason the resolver key is being exercised (recorded on-chain).
    /// `release_to_beneficiary_bps`: beneficiary's share of principal in basis points.
    /// `accrued_yield`: USDC yield earned (pass 0 on devnet without Kamino).
    pub fn resolver_release(
        ctx: Context<ResolverRelease>,
        trigger: ResolverTrigger,
        release_to_beneficiary_bps: u16,
        accrued_yield: u64,
    ) -> Result<()> {
        instructions::resolver_release::handler(ctx, trigger, release_to_beneficiary_bps, accrued_yield)
    }

    /// Cancel a vault before it has been funded (Created state only).
    /// Closes the vault account and returns rent to the creator.
    pub fn cancel(ctx: Context<Cancel>) -> Result<()> {
        instructions::cancel::handler(ctx)
    }
}

use anchor_lang::prelude::*;

// ── Vault state machine ───────────────────────────────────────────────────────

/// The four lifecycle states of a Vestro vault.
/// Transitions are one-way (no state can be revisited) except Disputed,
/// which can be reached from Active or ReleaseRequested.
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq)]
pub enum VaultLifecycle {
    /// Vault created. Terms set. Client invited. No funds deposited yet.
    Created,
    /// Client has deposited. Funds locked on-chain. Yield accruing.
    Active,
    /// Beneficiary has submitted a release request. Awaiting depositor approval.
    ReleaseRequested,
    /// A dispute has been declared by one of the parties.
    /// Only the Vestro resolver (+ one party co-signer) can release from here.
    Disputed,
    /// Vault settled. Funds and yield distributed. Final.
    Closed,
}

// ── Yield allocation ──────────────────────────────────────────────────────────

/// Who receives the yield accrued while the vault is Active.
/// Configured at vault creation — cannot be changed after deposit.
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq)]
pub enum YieldAllocation {
    /// All yield goes to the depositor (default). Rationale: it is their money.
    Depositor,
    /// All yield goes to the beneficiary.
    Beneficiary,
    /// Yield is split. `depositor_bps` is the depositor's share in basis points
    /// (e.g., 7000 = 70% to depositor, 30% to beneficiary). Must not exceed 10_000.
    Split { depositor_bps: u16 },
}

// ── Resolver trigger ──────────────────────────────────────────────────────────

/// Records why the Vestro resolver key was exercised.
/// Stored on-chain as part of the final vault state for auditability.
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq)]
pub enum ResolverTrigger {
    /// One party completed verified key recovery after loss or incapacity.
    LostKeyRecovery,
    /// A valid court order or arbitral award directed the release.
    CourtOrder,
    /// Both parties opted in to Vestro dispute arbitration.
    MutualArbitration,
}

// ── VaultState account ────────────────────────────────────────────────────────

/// The primary on-chain account for a Vestro vault.
///
/// PDA seeds: [VAULT_SEED, creator.key().as_ref(), vault_id.to_le_bytes()]
/// Space: calculated via the `space` constant below.
#[account]
pub struct VaultState {
    /// The Solana pubkey of the vault creator (typically the beneficiary/service provider).
    pub creator: Pubkey,

    /// The party who deposits USDC into the vault (typically the client).
    pub depositor: Pubkey,

    /// The party who receives the principal on release (typically the service provider).
    pub beneficiary: Pubkey,

    /// The Vestro resolver pubkey. Conditional 3rd signer. Dormant under normal operation.
    /// Can co-sign a release (together with one vault party) only under defined trigger conditions.
    pub resolver: Pubkey,

    /// The agreed USDC amount to be deposited. Enforced at deposit time.
    pub amount: u64,

    /// Determines who receives the accrued yield on vault close.
    pub yield_allocation: YieldAllocation,

    /// Current lifecycle state of the vault.
    pub lifecycle: VaultLifecycle,

    /// Encrypted metadata blob. Contains vault name, engagement terms, release conditions,
    /// and any other party-defined fields. Encrypted client-side via ECDH — the on-chain
    /// program stores only ciphertext. Only the two vault parties can decrypt.
    pub encrypted_metadata: Vec<u8>,

    /// SHA-256 hash of the plaintext metadata. Allows parties to verify integrity
    /// without decrypting on-chain.
    pub metadata_hash: [u8; 32],

    /// Monotonic ID used as part of the vault PDA seed. Allows a creator to have
    /// multiple vaults simultaneously.
    pub vault_id: u64,

    /// Unix timestamp when the vault was created.
    pub created_at: i64,

    /// Unix timestamp when the deposit was confirmed. None until Active.
    pub deposited_at: Option<i64>,

    /// Unix timestamp when the release was requested. None until ReleaseRequested.
    pub release_requested_at: Option<i64>,

    /// Unix timestamp when the vault was settled. None until Closed.
    pub closed_at: Option<i64>,

    /// Which party declared the dispute, if any.
    pub dispute_declared_by: Option<Pubkey>,

    /// The trigger reason used by the resolver, if the resolver key was exercised.
    pub resolver_trigger: Option<ResolverTrigger>,

    /// The Vestro flat fee charged at release, in USDC lamports.
    pub vestro_fee: u64,

    /// Bump seed for the vault PDA.
    pub bump: u8,
}

impl VaultState {
    /// Maximum on-chain space for VaultState.
    /// Breakdown:
    ///   discriminator          8
    ///   creator                32
    ///   depositor              32
    ///   beneficiary            32
    ///   resolver               32
    ///   amount                 8
    ///   yield_allocation       2  (enum tag 1 + u16 payload 2 = 3, padded to align)
    ///   lifecycle              1
    ///   encrypted_metadata     4 + 4096 (vec prefix + max bytes)
    ///   metadata_hash          32
    ///   vault_id               8
    ///   created_at             8
    ///   deposited_at           9  (Option<i64>)
    ///   release_requested_at   9
    ///   closed_at              9
    ///   dispute_declared_by    33 (Option<Pubkey>)
    ///   resolver_trigger       2  (Option<enum>)
    ///   vestro_fee             8
    ///   bump                   1
    ///   padding                ~50 (safety buffer)
    pub const SPACE: usize = 8 + 32 + 32 + 32 + 32 + 8 + 4 + 1 + (4 + 4096) + 32 + 8 + 8 + 9 + 9 + 9 + 33 + 2 + 8 + 1 + 64;
}

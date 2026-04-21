# Vestro

**Yield-bearing programmable escrow on Solana — built for B2B commercial transactions.**

> Your clients' locked funds should be working for you, not for the bank.

---

## What Is Vestro?

Vestro is a non-custodial escrow vault that earns yield while funds are locked. Two parties — typically a service provider and their client — commit USDC into a smart contract vault with defined release conditions. Funds are released only when both parties authorize. While locked, the USDC earns yield through Kamino Finance (Solana's largest USDC lending market). The vault record is tamper-proof, on-chain, and arbitration-ready.

**The problem it solves:** In traditional bank escrow, the interest earned on your locked funds goes to the bank or the escrow agent — not to you. IOLTA programs in the US collect an estimated $1–2 billion per year in interest on lawyers' trust accounts alone. That's interest on other people's money. Vestro returns it to the party whose money it is.

---

## Key Features

| Feature | Description |
|---|---|
| **Yield-bearing vaults** | USDC deposited earns yield via Kamino Finance CPI while locked |
| **2-of-3 multisig release** | Neither party can move funds without the other's authorization |
| **Conditional resolver key** | Vestro holds a dormant 3rd key — exercisable only under defined conditions (lost key, court order, mutual arbitration) |
| **Configurable yield allocation** | Yield to depositor (default), beneficiary, or a defined split |
| **Encrypted vault metadata** | Terms encrypted client-side via ECDH — Vestro's servers never see plaintext |
| **Flat fee pricing** | $25–$150 flat, not percentage-based; on a $500k vault, that's $150 vs. $10,000 at a bank |
| **Vault survivability** | If Vestro shuts down, the smart contract keeps running; parties retain direct access |

---

## Vault Lifecycle

```
[Service provider creates vault]
         ↓
[Client receives invite, reviews terms]
         ↓
[Client deposits USDC → Smart contract]
         ↓
[ACTIVE — funds earning yield via Kamino]
         ↓
[Service provider completes work → requests release]
         ↓
[Client approves → funds + yield distributed]
         ↓
[CLOSED]
```

**States:** `Created → Active → ReleaseRequested → Closed`  
**Dispute path:** `Active or ReleaseRequested → Disputed → resolver_release()`

---

## Smart Contract Architecture

Built in **Rust** using the **Anchor framework** on Solana.

### Instructions

| Instruction | Caller | Description |
|---|---|---|
| `create_vault` | Beneficiary | Initialize vault state; set parties, amount, yield allocation |
| `deposit` | Depositor | Transfer USDC to vault; open Kamino lending position |
| `request_release` | Beneficiary | Signal engagement complete; move to ReleaseRequested |
| `approve_release` | Depositor | Co-sign release; distribute principal + yield; charge Vestro fee |
| `declare_dispute` | Either party | Lock vault; escalate to resolver path |
| `resolver_release` | Vestro resolver + one party | Co-signed release on Disputed vault; trigger recorded on-chain |
| `cancel` | Creator | Cancel vault in Created state (before deposit); return rent |

### Resolver Trigger Conditions

The Vestro resolver key is **dormant** under normal operation. It can only be exercised co-signed with one vault party, and only under three conditions:

1. **Lost key / incapacity** — verified identity recovery after mandatory waiting period
2. **Court order** — valid court order or arbitral award directing release
3. **Mutual arbitration** — both parties opt in to Vestro's dispute process

### Account Structure

- **VaultState** — primary vault PDA; stores parties, amount, lifecycle, encrypted metadata, yield allocation, resolver trigger
- **VaultEscrow** — token account holding deposited USDC (controlled by vault PDA)

PDA seeds: `[VAULT_SEED, creator.key(), vault_id.to_le_bytes()]`

---

## Repository Structure

```
vestro-program/
├── programs/
│   └── vestro/
│       └── src/
│           ├── lib.rs              # Program entrypoint; instruction dispatch
│           ├── state.rs            # VaultState, VaultLifecycle, YieldAllocation, ResolverTrigger
│           ├── errors.rs           # Custom error codes
│           ├── constants.rs        # Seeds, fee tiers, limits
│           └── instructions/
│               ├── create_vault.rs
│               ├── deposit.rs
│               ├── request_release.rs
│               ├── approve_release.rs
│               ├── declare_dispute.rs
│               ├── resolver_release.rs
│               └── cancel.rs
├── tests/
│   └── vestro.ts                   # Anchor/Mocha integration tests
├── Anchor.toml
├── Cargo.toml
├── package.json
└── docs/
    ├── product.md                  # Product & architecture document
    └── user_manual.md              # End-user guide
```

---

## Getting Started

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install)
- [Solana CLI](https://docs.solana.com/cli/install-solana-cli-tools) (`>= 1.18`)
- [Anchor CLI](https://www.anchor-lang.com/docs/installation) (`>= 0.29`)
- [Node.js](https://nodejs.org/) and Yarn

### Build

```bash
anchor build
```

### Get Program ID

After first build, run:

```bash
anchor keys list
```

Copy the generated program ID and replace the placeholder in:
- `programs/vestro/src/lib.rs` — `declare_id!(...)`
- `Anchor.toml` — `[programs.localnet]` and `[programs.devnet]`

Then rebuild:

```bash
anchor build
```

### Run Tests (localnet)

```bash
anchor test
```

### Deploy to Devnet

```bash
solana config set --url devnet
anchor deploy --provider.cluster devnet
```

---

## Yield Integration

Vestro earns yield via **Kamino Finance** — the largest USDC lending market on Solana ($3.6B+ TVL). On deposit, the vault opens a Kamino lending position via CPI; on release, Vestro withdraws from Kamino and distributes principal + accrued yield per the vault's `YieldAllocation` setting.

On devnet without a live Kamino integration, pass `accrued_yield: 0` to `approve_release` and `resolver_release`.

---

## Fee Structure

Fees are charged at release and deducted automatically from the released amount.

| Vault Size (USDC) | Fee |
|---|---|
| < 10,000 | 25 USDC |
| 10,000 – 99,999 | 50 USDC |
| 100,000 – 499,999 | 100 USDC |
| 500,000 – 999,999 | 150 USDC |
| 1,000,000+ | Enterprise pricing |

---

## Use Cases

- **Professional services retainers** — law firms, agencies, consultants
- **Construction holdbacks** — statutory holdbacks (mandatory in Canadian provinces under Construction Act legislation)
- **M&A earnout payments** — post-closing performance milestones
- **Commercial settlement funds** — release conditioned on agreement execution
- **Cross-border B2B payments** — USDC settles in < 1 second, sub-cent fees, regardless of geography

---

## Documentation

| Document | Description |
|---|---|
| [Product Document](docs/product.md) | Architecture, business model, market analysis, regulatory posture |
| [User Manual](docs/user_manual.md) | End-user guide for service providers and depositors |

---

## Hackathon Context

Vestro was built for the **Colosseum Cypherpunk Hackathon 2026**.

**Tracks:** Payments · DeFi  
**One-liner:** Yield-bearing commercial escrow on Solana — the interest on your client's locked funds belongs to you, not the bank.

---

## License

MIT

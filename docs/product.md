# Vestro — Product & Research Document
**Version 1.1 | April 2026**
**Status: Internal working document — Colosseum Hackathon**

---

## Table of Contents

1. [The One-Paragraph Summary](#1-the-one-paragraph-summary)
2. [The Problem](#2-the-problem)
3. [The Solution](#3-the-solution)
4. [How Vestro Works](#4-how-vestro-works)
5. [Key Features](#5-key-features)
6. [Use Cases](#6-use-cases)
7. [Business Model](#7-business-model)
8. [Market Size & Opportunity](#8-market-size--opportunity)
9. [Technical Architecture](#9-technical-architecture)
10. [Competitive Landscape](#10-competitive-landscape)
11. [Regulatory Posture](#11-regulatory-posture)
12. [The Moat](#12-the-moat)
13. [Go-to-Market Strategy](#13-go-to-market-strategy)
14. [Risks & Mitigations](#14-risks--mitigations)
15. [Hackathon Positioning](#15-hackathon-positioning)
16. [Research Threads](#16-research-threads)

---

## 1. The One-Paragraph Summary

Vestro is a yield-bearing programmable escrow vault built on Solana for B2B commercial transactions. Two parties — typically a service provider and their client — lock USDC into a smart contract vault with defined release conditions. Funds are released only when both parties authorize. While funds sit in the vault, they earn yield through a Solana lending protocol. The vault record is tamper-proof, on-chain, and arbitration-ready if a dispute arises. Vestro replaces the traditional bank escrow arrangement with something faster, cheaper, non-custodial, and financially productive.

---

## 2. The Problem

### 2.1 The Traditional Escrow Problem

Commercial escrow exists to solve a fundamental trust problem: Party A must pay Party B, but Party A wants assurance that Party B delivers, and Party B wants assurance that Party A actually has the money. The traditional solution — a neutral third party (bank, lawyer, escrow company) holding funds — works, but comes with significant costs:

- **Slow setup**: Days to weeks to establish an escrow account, KYC the parties, and draft the escrow agreement
- **High fees**: Bank escrow typically costs 0.5%–2%+ of the transaction value. On a $500,000 M&A earnout, that is $2,500–$10,000 in fees to a bank that does nothing except hold the money
- **Interest goes to the wrong party**: In most jurisdictions, interest earned on escrowed funds goes to the escrow agent (the bank or lawyer's trust account foundation), not to the depositing party. In the US, IOLTA programs collect this interest for legal aid. In Canada, the Law Foundation receives it. The party whose money it is receives nothing
- **Opacity**: The party depositing money has no real-time visibility into whether their funds are safe, earning anything, or being held correctly
- **Intermediary risk**: A traditional escrow agent holds funds in their own account. They could, in theory, mishandle them — through fraud, bankruptcy, or operational error
- **No programmability**: Traditional escrow cannot enforce milestone-based releases, automatic timeouts, or conditional logic without manual human intervention at every step

### 2.2 The Crypto Escrow Problem

On-chain escrow exists in crypto, but has historically been built for crypto-native users and crypto-native use cases (NFT trades, token deals, DeFi protocol interactions). These tools:

- Require technical sophistication to use
- Deal in volatile assets, which is unacceptable for commercial transactions
- Lack legal-grade clause infrastructure
- Are not designed for the professional services market (lawyers, contractors, consultants, agencies)
- Generate no yield, or yield that is complex to access
- Have no dispute resolution pathway that interfaces with the legal system

### 2.3 The Yield Gap

This is the sharpest problem Vestro solves. In the US alone, IOLTA (Interest on Lawyers' Trust Accounts) programs collect an estimated **$1–1.5 billion per year** in interest on lawyers' client trust accounts. That is interest generated on clients' money — and the clients receive none of it. The same dynamic exists in real estate, construction holdbacks, M&A earnouts, and commercial settlement funds.

Globally, the amount of commercial money held in escrow at any given time is massive. A 4% annualized yield on $100,000 held for 60 days is approximately $657. On a construction project with a $2M holdback held for 6 months, the yield is approximately $40,000. This money currently either goes to the bank, the escrow agent, or a legal foundation. Vestro returns it to the party whose money it is.

---

## 3. The Solution

Vestro provides:

1. **A programmable escrow vault on Solana** — funds are locked in a smart contract, not with a third party
2. **Mutual release authorization** — neither party can access funds without the other's approval; Vestro holds a conditional resolver key as the third signer
3. **Automatic yield generation** — funds earn interest through a Solana lending protocol while locked
4. **Yield configurability** — parties agree at vault creation who receives the yield (depositor by default; beneficiary; split)
5. **End-to-end encrypted vaults** — all vault data (terms, party information, conditions, balances) is encrypted per vault; Vestro's servers never see plaintext; only the parties to a vault can decrypt its contents
6. **Role-aware access control** — a profile manager sees all vaults across their accounts; individual accounts see only their own vaults; cross-account visibility is structurally impossible
7. **On-chain audit trail** — every deposit, release, and yield accrual is permanently recorded on the Solana blockchain
8. **Legal-grade clause infrastructure** — vault terms can embed standard commercial conditions in plain language
9. **Delegated wallets** — every Vestro profile generates a platform-managed wallet (Privy MPC); no external wallet required; users onboard with email or social login
10. **Arbitration-ready records** — vault records can be exported and used as evidence in dispute resolution proceedings; court-ordered releases are executable via the Vestro resolver key

---

## 4. How Vestro Works

### The Vault Lifecycle

```
[Service Provider creates vault]
        ↓
[Vault terms set: amount, yield allocation, release conditions]
        ↓
[Client receives invite, reviews terms]
        ↓
[Client deposits USDC → Smart Contract]
        ↓
[Vault: ACTIVE — funds earning yield]
        ↓
[Service Provider completes work → requests release]
        ↓
[Client approves release]
        ↓
[Funds transferred to beneficiary wallet]
        ↓
[Vault: CLOSED]
```

### Vault States

| State | Description |
|---|---|
| **Created** | Vault initialized; client invited; no funds deposited |
| **Active** | Funds locked in smart contract; yield accruing |
| **Release Requested** | Beneficiary has requested release; awaiting depositor approval |
| **Closed** | Both parties approved; funds transferred; vault finalized |

### The Release Rule — 2-of-3 Multisig

No funds move without authorization. Vestro operates a **2-of-3 multisig** structure:

| Signer | Identity | Normal role |
|--------|----------|-------------|
| **Party A** | Depositor | Approves release requests |
| **Party B** | Beneficiary | Submits release requests |
| **Vestro Resolver** | Vestro (operator) | Conditional — see below |

Under normal operation, funds require both Party A and Party B to authorize release. The Vestro resolver key is **dormant** — it cannot be exercised unilaterally or as a matter of convenience.

**Resolver trigger conditions (the only circumstances where Vestro exercises the 3rd key):**

1. **Lost key / incapacity** — one party initiates a verified recovery process (identity re-verification, mandatory waiting period), and the counterparty is notified and given opportunity to object. Vestro then co-signs with the remaining party.
2. **Court order** — a valid court order or arbitral award directs release to a specific party. Vestro verifies the order off-chain and executes the direction on-chain. The vault record reflects the court-ordered release.
3. **Mutual deadlock + agreed escalation** — both parties formally request Vestro to resolve a dispute (opt-in arbitration). Vestro follows its published dispute resolution policy.

**What Vestro does NOT do:** Vestro will not exercise the resolver key based on one party's unilateral claim that the other is in breach. The resolver is a safety mechanism, not an adjudicator of contract disputes. Disputes about whether a milestone was achieved go to the underlying contract's dispute resolution mechanism (or PAC arbitration). The resolver key handles structural failures — lost keys, incapacity, court orders — not commercial disagreements.

**Why Vestro holds the 3rd key (not a DAO or protocol):** Full decentralization fails at the human layer. Courts issue orders to identifiable parties, not smart contracts. A party claiming lost keys needs an identifiable counterparty to verify against. Vestro holding the resolver key is the compliant answer — it is what traditional escrow agents do. Vestro accepts the fiduciary-adjacent obligations this creates and documents them in its Terms of Service.

### Yield Mechanics

Once a vault is Active, Vestro deploys the USDC principal into a Solana lending protocol (target: Kamino Finance, the largest USDC lending market on Solana by TVL). The vault receives a yield-bearing token representing the deposit. As yield accrues, the vault balance grows. At release, the accumulated yield is distributed according to the yield allocation set at vault creation.

Yield is variable. It is not guaranteed. Rates move with market conditions. Vestro displays real-time rates on the vault dashboard. The key point: the yield exists, it is material, and it previously went to the bank. Now it goes to the parties.

---

## 5. Key Features

### End-to-End Encrypted Vaults
Every vault is independently encrypted. Vault terms, party identities, release conditions, and transaction metadata are encrypted client-side before anything reaches the chain or Vestro's servers. The encryption key is derived from the parties' keys — only the vault's two parties can decrypt its contents. Vestro's infrastructure handles only ciphertext.

**Profile-level access model:**
- A Vestro profile can manage multiple wallets/accounts (e.g., a firm with several projects)
- The profile manager (the controlling identity) can view all vaults across their accounts
- An individual account sees only the vaults it is a party to
- Cross-account visibility is structurally impossible — there is no Vestro admin view of vault contents

### Delegated Wallets (Stage 1)
Every Vestro profile automatically generates a platform-managed embedded wallet powered by Privy (MPC-based key management). Users do not need Phantom, Backpack, or any external wallet to use Vestro. Onboarding is email or social login — the wallet is created in the background.

Key properties:
- Private key is split using MPC — no single party (including Privy) holds the full key
- User can export their key at any time and interact with the smart contract directly
- Vault survivability is preserved — if Vestro shuts down, the user still controls their wallet and can interact with the on-chain program
- Experienced crypto users can optionally connect an external wallet instead of using the delegated wallet

### Non-Custodial (Funds)
Vestro never holds funds. The smart contract holds funds. Vestro cannot freeze, redirect, or misappropriate any vault balance. This is a qualitative trust advantage over any traditional escrow arrangement. Note: Vestro holds a conditional resolver key (see §4) — this is the narrowly scoped exception, exercisable only under defined trigger conditions.

### Flat Fee Pricing

| Vault Size (USDC) | Fee |
|---|---|
| Under 10,000 | 25 USDC |
| 10,000 – 99,999 | 50 USDC |
| 100,000 – 499,999 | 100 USDC |
| 500,000 – 999,999 | 150 USDC |
| 1,000,000+ | Enterprise pricing |

Deducted automatically at release. No setup fees, no monthly fees, no percentage-of-transaction charges. On a $500,000 vault, the fee is $150 versus $2,500–$10,000 at a bank.

### Partial Releases
Milestone-based payments work through partial releases. The full project budget is committed upfront in one vault. The service provider requests releases against it as milestones are achieved. Each release requires client approval. The unreleased balance continues earning yield between milestones.

### Configurable Yield Allocation
- Yield to depositor (default)
- Yield to beneficiary
- Defined split (e.g., 70/30)
- Yield as part of service fee structure

### Arbitration-Ready Records
Every vault action (deposit, release request, approval, transfer) generates an on-chain transaction record. These records are tamper-proof and time-stamped. They can be exported as a structured transaction history for use in dispute proceedings, arbitration, or litigation. The record exists permanently on the Solana blockchain regardless of whether Vestro continues to operate.

### Vault Survivability
If Vestro ceases to operate, the smart contract continues to function. Funds remain accessible. Both parties can interact with the smart contract directly through the Solana blockchain without Vestro's interface. This eliminates platform concentration risk for enterprise users.

---

## 6. Use Cases

### 6.1 Professional Services Retainers
A lawyer, agency, or consultant places the client's retainer in a Vestro vault. The client deposits upfront. The service provider requests drawdowns against the retainer as work is performed. The client approves each drawdown. The unused retainer balance earns yield, which returns to the client. This replaces manual invoice cycles and gives both parties real-time visibility into the retainer balance.

### 6.2 Construction Holdbacks
In construction, the client (owner) typically holds back 10–15% of total contract value until final delivery and deficiency sign-off. This holdback — sometimes called a "statutory holdback" (mandatory in Canada under provincial construction acts) — sits in a bank account earning nothing, or earning interest that goes to the bank. Vestro holds the holdback in a vault. The contractor requests release at project completion and deficiency clearance. The client approves after punch-list sign-off. The holdback earns yield — returned to the client.

### 6.3 M&A Earnout Payments
In acquisitions, a portion of the purchase price is frequently tied to post-closing performance milestones. These earnout amounts can be placed in a Vestro vault at closing. Release is conditioned on verified milestone achievement. Both parties must agree to release. The earnout balance earns yield while locked.

### 6.4 Commercial Settlement Funds
Parties settling a legal dispute can place the settlement amount in a Vestro vault, with release conditioned on execution and delivery of the settlement agreement. This gives the recipient confidence that the money exists and is accessible before they sign. It gives the payor confidence that funds will not be released until the conditions are met.

### 6.5 Real Estate Deposits
Purchasers of real estate typically place a deposit (1–5% of purchase price) that sits in trust with the vendor's lawyer or a real estate broker pending closing. Vestro can hold this deposit non-custodially with configurable yield and dual-party release.

### 6.6 International B2B Payments with Performance Conditions
A business in North America engaging a vendor in Latin America (or vice versa) cannot easily use traditional bank escrow across jurisdictions. USDC on Solana settles in seconds with sub-cent transaction costs, regardless of geography. Vestro enables cross-border commercial escrow that is faster and cheaper than any wire-based alternative.

---

## 7. Business Model

### Revenue Model
- **Flat fee per vault** — see fee table above. Revenue scales with vault count, not vault size.
- **Enterprise contracts** — volume agreements with law firms, real estate brokerages, or construction companies running high vault counts.
- **Yield spread (future)** — potential to capture a small percentage of yield generated on vault balances. Not pursued in Stage 1.

### Cost Structure
- Vestro has **no capital at risk**. Funds held in vaults are not Vestro's.
- Primary costs: engineering, smart contract audits, customer support, compliance.
- No bank licensing required for Stage 1 (unregulated commercial escrow between businesses).

---

## 8. Market Size & Opportunity

| Market | Size |
|---|---|
| Global escrow services market | ~$3–5B annually in fees |
| US IOLTA interest pool (4% environment) | $5–10B annually |
| Canadian construction holdbacks | $20–40B sitting in banks at any time |
| Global M&A earnout balances | $200–600B |

### Why Solana
- 65,000+ TPS vs. Ethereum's ~15 TPS
- Transaction fees < $0.01 vs. Ethereum's $5–50+
- Deepest USDC liquidity of any non-Ethereum chain
- Kamino Finance: $3.6B+ TVL, largest USDC lending market on Solana
- Sub-second finality

---

## 9. Technical Architecture

### Smart Contract Layer (Rust / Anchor)
Core instructions: `create_vault`, `deposit`, `request_release`, `approve_release`, `declare_dispute`, `resolver_release`, `cancel`

Core accounts:
- **VaultState** — vault metadata (encrypted): parties, amount, yield allocation, state, timestamps
- **VaultEscrow** — token account holding deposited USDC

### Encryption Layer
All vault metadata is encrypted client-side before being sent on-chain or to Vestro's servers.
- Per-vault symmetric encryption key derived from both parties' public keys (ECDH key agreement)
- What goes on-chain: encrypted blob + SHA-256 integrity hash
- Vestro's server role: routes encrypted payloads; stores no plaintext

### Delegated Wallet Layer (Privy MPC)
- MPC-based embedded wallet with native Solana support
- Onboarding: email or social login — wallet generated automatically
- External wallet option for experienced users

### Yield Integration (Kamino CPI)
On deposit: USDC → Kamino → kUSDC (yield-bearing). On release: kUSDC → USDC + yield → distributed per `YieldAllocation`.

### Frontend (Next.js / TypeScript)
- Next.js 14 + TypeScript
- Privy SDK (delegated wallets) + Solana Wallet Adapter (external wallets)
- Helius RPC, Tailwind CSS, Vercel deployment

---

## 10. Regulatory Posture

### Stage 1 — Unregulated Commercial B2B Escrow
Commercial escrow between businesses is generally not regulated in most jurisdictions as long as no money transmission license is required and the platform does not take deposits in its own name. Vestro's non-custodial architecture addresses most of this. Vestro's role as resolver key holder is documented in Terms of Service.

### Stage 2 — Regulated Trust Markets
Targeting lawyers' trust accounts, real estate deposits, and construction holdbacks will require jurisdiction-specific regulatory analysis and possible MSB registration.

### Próspera Advantage
Próspera ZEDE (Honduras) has a regulatory framework that permits novel financial services structures. Stage 2 regulated deployment could be piloted in Próspera before scaling to Canada or the US.

---

## 11. The Moat

**Technical (Stage 1):** Non-custodial smart contract architecture; Kamino yield integration; Solana fee/speed advantage.

**Legal/Regulatory (Stage 2):** Builder is a legal engineer with deep Próspera ZEDE expertise; Próspera regulatory sandbox for Stage 2; clause library and arbitration-ready record infrastructure; understanding of trust account law (BC, Canada, US).

**Distribution:** Darien Village (construction project in Próspera) as warm pilot; Superteam Canada network; Próspera ecosystem as initial user base.

---

## 12. Go-to-Market Strategy

| Phase | Timeline | Goal |
|---|---|---|
| Phase 1 — Hackathon | April–May 2026 | Submit to Colosseum Cypherpunk |
| Phase 2 — Pilot | Q3 2026 | Deploy Darien Village holdback; 3–5 Próspera beta users |
| Phase 3 — Early Commercial | Q4 2026 | Open to general B2B; BC construction, agency, consulting |
| Phase 4 — Regulated Markets | 2027+ | BC lawyer trust accounts; real estate deposits |

---

## 13. Risks & Mitigations

| Risk | Severity | Mitigation |
|---|---|---|
| Smart contract vulnerability | High | Third-party audit before mainnet; bug bounty |
| Yield protocol failure (Kamino) | Medium | Yield ≠ principal; protocol risk disclosure |
| Regulatory reclassification | Medium | Non-custodial architecture; staged market entry |
| Counterparty non-approval (funds stuck) | **Resolved** | 2-of-3 multisig with resolver; lost key recovery; court-order execution |
| USDC depeg | Low | Circle-issued with reserves; risk disclosed |
| Technical co-founder gap | High | Critical path — recruit via Superteam Canada |
| Adoption friction (non-crypto users) | **Substantially mitigated** | Privy delegated wallets; email/social onboarding |

---

## 14. Hackathon Positioning

**The Pitch:** "Vestro is yield-bearing commercial escrow on Solana — your clients' locked funds should be working for you, not for the bank."

**Why This Wins at Cypherpunk:** Non-custodial architecture (no bank holds your money), yield demonstrates on-chain infrastructure creates genuinely better outcomes than the traditional system.

**The $18–20B Talking Point:** IOLTA programs in the US collect ~$1–2B per year in interest on lawyers' trust accounts alone. That is interest on other people's money. At the scale of all commercial escrow globally, the number is far larger.

**Differentiator vs. Other Hackathon Submissions:** Most escrow submissions are (a) P2P consumer tools, (b) pure DeFi instruments, or (c) DAO governance tools. Vestro is none of these — it is a professional services B2B product with a traditional-market wedge strategy.

---

## 15. Research Threads

**Technical:** Kamino CPI integration; Privy SDK for Solana; ECDH key agreement for per-vault encryption; Anchor account model for 2-of-3 multisig with conditional resolver PDA; partial release vaults.

**Regulatory:** Money transmitter license by state (US); BC MSB registration; Próspera financial services regulation; Construction Act holdback requirements (Canada).

**Go-to-Market:** Law firm trust account software landscape; construction management software integration; agency payment tools; Superteam Canada developer recruiting.

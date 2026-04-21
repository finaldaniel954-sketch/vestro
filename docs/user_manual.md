# Vestro User Manual

**Version 1.0 | March 2026**

---

## Table of Contents

1. [Welcome to Vestro](#1-welcome-to-vestro)
2. [Key Concepts](#2-key-concepts)
3. [Getting Started](#3-getting-started)
4. [For Service Providers: Creating and Managing Vaults](#4-for-service-providers-creating-and-managing-vaults)
5. [For Clients (Depositors): Receiving an Invite and Depositing](#5-for-clients-depositors-receiving-an-invite-and-depositing)
6. [Vault States](#6-vault-states)
7. [Yield](#7-yield)
8. [Security](#8-security)
9. [Fees](#9-fees)
10. [Disputes](#10-disputes)
11. [Supported Use Cases](#11-supported-use-cases)
12. [Frequently Asked Questions](#12-frequently-asked-questions)
13. [Glossary](#13-glossary)

---

## 1. Welcome to Vestro

Vestro is a business-to-business escrow platform built on the Solana blockchain. It allows two parties — typically a service provider and their client — to place funds in a secure, neutral holding structure until both sides agree to release them.

Vestro replaces the traditional bank escrow or letter-of-credit arrangement with a faster, lower-cost alternative that does not require a third-party intermediary to hold your money. Instead, the funds are governed by a smart contract: a self-executing program that enforces the agreed release conditions automatically and transparently.

**What Vestro is designed for:**

- Retainer agreements
- Project milestone holdbacks
- M&A earnout payments
- Settlement funds
- Commercial milestone payments

**What makes Vestro different from a traditional escrow:**

| Feature | Traditional Bank Escrow | Vestro |
|---|---|---|
| Who holds the funds | The bank | A smart contract — no third party |
| Setup time | Days to weeks | Minutes |
| Yield on held funds | Rare; goes to the bank | Yes; goes to you by default |
| Release mechanism | Bank processes the instruction | Both parties sign on-chain |
| Audit trail | Bank records | Public blockchain record |
| Cost | 0.5% – 2%+ | Flat fee per vault |

Vestro is designed for lawyers, contractors, agencies, consultants, and businesses. You do not need prior experience with blockchain technology to use it. If you can use online banking, you can use Vestro.

---

## 2. Key Concepts

### Vault

A vault is the core unit of Vestro. It is a single escrow arrangement between two parties. A vault holds a defined amount of USDC (a US dollar-denominated digital currency), has named parties, and releases funds only when both parties authorize it. Think of a vault as a jointly controlled holding account.

### Depositor

The depositor is the party who places funds into the vault — typically the client who is paying for goods or services. The depositor controls when the funds go in, but cannot unilaterally pull them out once deposited.

### Beneficiary

The beneficiary is the party who receives the funds upon release — typically the service provider or payee. The beneficiary typically initiates the vault and requests release when their work is complete.

### Multisig Release

"Multisig" stands for multiple signatures. In Vestro, releasing funds from a vault requires authorization from both the depositor and the beneficiary. Neither party can release funds on their own. Both must approve. This is the core protection that makes Vestro neutral and trustworthy for both sides.

### Yield

While funds sit in a vault, Vestro deploys them into a secure, short-term lending protocol on Solana to earn interest. This yield accrues on the deposited principal. By default, all yield goes back to the depositor. Vault terms can specify otherwise — for example, splitting yield, or directing it to the beneficiary as part of the commercial arrangement.

### USDC

USDC is a digital currency pegged 1:1 to the US dollar. One USDC equals one US dollar. It is issued by Circle, a regulated financial institution. Vestro uses USDC exclusively. You do not need to buy, sell, or understand other cryptocurrencies to use Vestro.

### Wallet

A wallet is a software application that stores your USDC and signs transactions on your behalf. Think of it as your online banking app for Solana. Vestro is compatible with Phantom, Backpack, and other standard Solana wallets. You will need a wallet to deposit or receive funds.

---

## 3. Getting Started

### 3.1 Creating an Account

1. Go to [vestro.app] and click **Sign Up**.
2. Enter your name, email address, and create a password.
3. Verify your email address using the link sent to your inbox.
4. Complete any required identity verification steps, which may include uploading a government-issued ID depending on your transaction volume.

### 3.2 Connecting a Wallet

Vestro requires a Solana-compatible wallet to hold and transfer USDC. If you do not already have one, we recommend Phantom (phantom.app), which is free and takes approximately five minutes to set up.

To connect your wallet:

1. Install the Phantom browser extension or mobile app.
2. Create a new wallet and securely save your recovery phrase. **Your recovery phrase is the master key to your wallet. Store it offline and never share it.**
3. In Vestro, go to **Settings → Wallet** and click **Connect Wallet**.
4. Follow the prompts to authorize the connection.

Once connected, your wallet address will appear in your Vestro profile. You do not need to purchase any cryptocurrency other than USDC. Vestro will prompt you if you need a small amount of SOL (Solana's native token) to cover transaction fees, which are typically less than one cent per transaction.

### 3.3 Acquiring USDC

If you do not already hold USDC, you can acquire it through:

- A regulated exchange such as Coinbase or Kraken
- A wire transfer or ACH from your bank (through Circle's platform at circle.com)
- Your counterparty sending USDC directly to your wallet address

USDC acquired on any platform can be sent to your Solana wallet and used in Vestro.

---

## 4. For Service Providers: Creating and Managing Vaults

### 4.1 Creating a Vault

As the service provider, you typically initiate the vault. Here is the step-by-step process:

**Step 1: Start a New Vault**

From your Vestro dashboard, click **New Vault**. You will be prompted to give the vault a name (for example, "Retainer — Acme Corp Q2 2026" or "Settlement — Smith v. Jones").

**Step 2: Set the Vault Terms**

Fill in the following fields:

- **Amount**: The total USDC to be held in the vault.
- **Currency**: USDC (fixed).
- **Purpose**: A brief description of the underlying transaction (for your records and your client's review).
- **Release condition**: Optional plain-language description of what triggers release (e.g., "Upon delivery of final deliverables as confirmed by both parties").
- **Yield allocation**: Select who receives the yield — Depositor (default), Beneficiary, or a defined split.
- **Expiry (optional)**: A date after which either party may request a review if funds have not been released.

**Step 3: Invite Your Client**

Enter your client's email address. Vestro will send them an invitation to review the vault terms and deposit funds. You can also share a direct vault link.

**Step 4: Confirm and Publish**

Review the vault summary, then click **Create Vault**. The vault will appear in your dashboard with the status **Created**, indicating it is waiting for your client to deposit.

### 4.2 Inviting Your Client

Your client will receive an email from Vestro with:

- A link to the vault
- A summary of the vault terms
- Instructions for creating an account and connecting a wallet if they do not already have one

You can monitor whether your client has accepted the invitation and deposited from your dashboard. If your client has not deposited within a reasonable timeframe, you can resend the invite from the vault detail page.

### 4.3 Managing Active Vaults

Once your client has deposited and the vault status changes to **Active**, you will see the vault in your dashboard under **Active Vaults**.

From the vault detail page you can:

- View the current vault balance (principal + accrued yield)
- Download a transaction summary for your records
- Communicate with your client through the vault's message thread
- View the on-chain transaction ID for independent verification

### 4.4 Requesting Release

When you have fulfilled the conditions of the engagement and wish to receive payment:

1. Navigate to the vault detail page.
2. Click **Request Release**.
3. Optionally, add a note to your client (e.g., "Final deliverables uploaded to shared drive on 28 March 2026. Please approve release.").
4. Click **Confirm**. The vault status will change to **Release Requested**.

Your client will receive an email notification prompting them to review and approve. The funds will not move until your client approves. See Section 5.4 for the client's approval steps.

### 4.5 Partial Releases

If your agreement involves milestone payments, you can request a partial release rather than the full vault balance. To do this, enter the amount to be released in the **Request Release** flow. Vestro will release that amount to your wallet while the remaining balance stays locked in the vault.

---

## 5. For Clients (Depositors): Receiving an Invite and Depositing

### 5.1 Receiving an Invite

When your service provider creates a vault and names you as the depositor, you will receive an email from Vestro with:

- A summary of the vault terms (amount, purpose, yield allocation)
- A link to review and accept

If you do not have a Vestro account, follow the link to create one. If you already have an account, the vault will appear in your dashboard under **Pending Deposits**.

### 5.2 Reviewing Vault Terms

Before depositing, carefully review:

- **Amount**: Is this the amount you agreed to hold in escrow?
- **Purpose**: Does the description accurately reflect the engagement?
- **Yield allocation**: Who receives any interest earned while funds are held?
- **Release condition**: Do you understand what triggers release?

If anything is incorrect, contact your service provider to have them update the vault terms before you deposit. You are under no obligation to deposit until the terms are acceptable to you.

### 5.3 Depositing Funds

Once you are satisfied with the vault terms:

1. Click **Deposit Funds** on the vault detail page.
2. Vestro will display the wallet address for the vault smart contract.
3. From your connected wallet, send the exact USDC amount specified in the vault terms to that address.
4. Vestro will detect the deposit automatically (usually within 30 seconds).
5. The vault status will update to **Active**.

Important: Send only the exact amount specified, and only USDC on Solana. Sending a different token or the wrong amount may cause a delay that requires manual resolution.

### 5.4 Approving Release

When your service provider requests a release, you will receive an email notification. To approve:

1. Navigate to the vault detail page.
2. Review the release request and any notes from the service provider.
3. If you are satisfied that the conditions have been met, click **Approve Release**.
4. Confirm the transaction in your wallet when prompted.

Funds will transfer to the beneficiary's wallet immediately upon your approval. The vault status will change to **Closed**.

If you do not agree that the conditions have been met, do not approve. See Section 10 (Disputes) for guidance on what to do when parties disagree.

---

## 6. Vault States

Every vault moves through a defined lifecycle. The current state is always visible on the vault detail page and in your dashboard.

| State | What It Means |
|---|---|
| **Created** | The vault has been set up by the service provider. The client has been invited but has not yet deposited. No funds are locked. |
| **Active** | The client has deposited funds. Both parties are bound. The smart contract is holding the USDC and generating yield. Neither party can unilaterally withdraw. |
| **Release Requested** | The service provider has requested that funds be released. The client has received a notification and must approve before any funds move. |
| **Closed** | Both parties approved the release. Funds have been transferred to the beneficiary's wallet. The vault is finalized and cannot be reopened. |

There is no "cancelled" state once a vault is Active. If both parties agree that the funds should be returned to the depositor rather than paid to the beneficiary, they can execute a release back to the depositor's wallet using the same two-party approval process.

---

## 7. Yield

### What Is Yield?

While your funds are locked in an Active vault, Vestro automatically deploys the principal into a secure, short-term lending protocol on the Solana network. This earns interest — called yield — on the deposited balance.

Yield is variable. It depends on prevailing market rates for short-term lending and is not guaranteed. Vestro does not promise a specific return. Rates are displayed on the vault detail page and updated in real time.

### Who Receives the Yield?

By default, all accrued yield is returned to the depositor at the time of final release. For example, if a client deposits 100,000 USDC and the vault is Active for 60 days at a 4% annualized yield, the depositor would receive approximately 657 USDC in yield when the vault closes (in addition to any return of principal if applicable).

Vault terms can be configured differently:

- **Yield to beneficiary**: The service provider receives all accrued yield.
- **Split yield**: A defined percentage goes to each party.
- **Yield as compensation**: Some agreements treat yield as part of the service provider's fee structure.

The yield allocation is set at vault creation and agreed to by both parties before any funds are deposited. It cannot be changed after the vault becomes Active.

### Yield Is Not Guaranteed Capital

Yield protocols carry minimal but non-zero risk. Vestro selects established, audited lending protocols and monitors them continuously. In the event of an unexpected protocol disruption, the maximum exposure is the yield earned, not the principal. Vestro maintains transparency about which protocols are in use at any given time.

---

## 8. Security

### Non-Custodial Architecture

Vestro never holds your funds. When you deposit into a vault, your USDC is transferred directly to a smart contract on the Solana blockchain. Vestro does not have a private key or administrative control over the vault. This means:

- Vestro cannot freeze your funds
- Vestro cannot redirect your funds to another party
- Vestro cannot be compelled to release your funds without both parties' authorization
- A Vestro employee cannot misappropriate your funds

This is meaningfully different from a traditional escrow agent, who holds assets in their own account and could, in theory, mishandle them.

### Smart Contract Audit

The Vestro smart contract has been audited by an independent third-party security firm. The audit report is publicly available on vestro.app/security. The audit covered:

- Access control logic (who can authorize what)
- Release condition enforcement
- Yield protocol integration
- Edge cases including failed transactions and partial releases

### On-Chain Verifiability

Every deposit, yield accrual, and release is recorded permanently on the Solana blockchain. You can verify any transaction independently using a public blockchain explorer such as Solscan (solscan.io) by entering your vault's transaction ID, which is displayed on the vault detail page.

This means your escrow record is not dependent on Vestro's continued operation. The transaction history exists on the public ledger regardless of what happens to Vestro as a company.

### Two-Factor and Wallet Security

Vestro recommends enabling two-factor authentication on your Vestro account. Your connected wallet provides a second layer of security: any transaction (deposit, approval, release) must be confirmed by your wallet, which is protected by your private key or hardware device.

---

## 9. Fees

Vestro charges a flat fee per vault, deducted at the time of final release. There are no setup fees, monthly fees, or fees for inviting counterparties.

| Vault Size (USDC) | Fee |
|---|---|
| Under 10,000 | 25 USDC |
| 10,000 – 99,999 | 50 USDC |
| 100,000 – 499,999 | 100 USDC |
| 500,000 – 999,999 | 150 USDC |
| 1,000,000+ | Contact Vestro for enterprise pricing |

Fees are deducted automatically from the released amount at the time of release. The parties should account for this in their commercial arrangements.

Blockchain transaction fees (called "gas" in other contexts; called "transaction fees" on Solana) are separate and minimal — typically less than $0.01 per action. These are paid by the user initiating the transaction and are not collected by Vestro.

---

## 10. Disputes

### What Happens If the Counterparty Does Not Approve?

Vestro does not have a built-in dispute arbitration function. There is no unilateral release mechanism. If the depositor does not approve the service provider's release request, the funds remain in the vault. Neither party can access them without the other's agreement.

This is by design. Vestro is a neutral holding mechanism, not a judge.

### Your Options When Parties Disagree

If the parties cannot agree on whether release conditions have been met, the following paths are available:

**1. Negotiation**
Both parties can use the vault's message thread to communicate and resolve the disagreement directly.

**2. Contractual Dispute Resolution**
Most commercial agreements that use Vestro will have an underlying contract with a dispute resolution clause — mediation, arbitration, or litigation. The outcome of that process can instruct the parties on how to proceed. Once a binding resolution is reached (arbitral award, court order, settlement agreement), the prevailing party can instruct the other party to authorize release accordingly.

**3. Mutual Agreement to Return Funds**
If the project is abandoned or the parties mutually agree to unwind the arrangement, both parties can authorize a release back to the depositor's wallet using the standard release approval process.

**4. Expiry-Triggered Review**
If an optional expiry date was set at vault creation and that date has passed without release, either party may contact Vestro Support to initiate a formal review. Vestro may assist in facilitating communication, but cannot compel release.

### No Unilateral Release — Ever

This cannot be overstated: there is no scenario in which one party can release funds without the other's authorization. This protects both sides equally. Service providers are protected from clients who withhold payment without cause. Clients are protected from service providers who demand payment before work is complete.

---

## 11. Supported Use Cases

### Retainer Agreements

A law firm, agency, or consultant places a defined retainer amount in a vault at the start of an engagement. The client deposits upfront. The service provider requests releases against the retainer as hours or milestones are consumed. The client approves each drawdown. The process replaces manual invoice-and-pay cycles with a single funded vault.

### Project Holdbacks

In construction and professional services, clients often hold back 10–15% of total payment until final delivery and sign-off. Vestro holds the holdback amount in a vault. The contractor requests release at project completion; the client approves after punch-list sign-off. The holdback earns yield while held, which typically goes back to the client.

### M&A Earnout Payments

In an acquisition, a portion of the purchase price may be tied to post-closing performance. That amount can be placed in a Vestro vault at closing and released upon verified achievement of earnout targets. Both parties agree on release; neither can be held hostage.

### Settlement Funds

Parties settling a legal dispute can place the settlement amount in a Vestro vault, with release conditioned on execution of the settlement agreement or other agreed conditions. This gives the recipient confidence that funds are available before signing, and gives the payor confidence that funds will not be released prematurely.

### Milestone Payments

Any staged payment schedule — software development, content production, consulting deliverables — can be structured as a single vault with sequential partial releases. Each milestone triggers a release request; each approval confirms acceptance. The full project budget is committed upfront, reducing collection risk for the service provider and ensuring accountability for the client.

---

## 12. Frequently Asked Questions

**Q: Is Vestro a bank?**
No. Vestro is not a bank, financial institution, or escrow agent in the traditional sense. Vestro provides software infrastructure. Your funds are held by a smart contract, not by Vestro.

**Q: Is USDC safe?**
USDC is issued by Circle, which is regulated and holds reserves in cash and short-term US government securities. USDC is designed to maintain a 1:1 peg with the US dollar. Like any financial product, it carries risk, but USDC is one of the most widely used and scrutinized dollar-denominated digital assets in the world.

**Q: What if I don't have a crypto wallet?**
You will need one to use Vestro. Phantom (phantom.app) is free, takes about five minutes to set up, and is designed for non-technical users. Vestro's onboarding flow includes a wallet setup guide.

**Q: Can I use Vestro for transactions in other currencies?**
Vestro currently supports USDC only. USDC is denominated in US dollars. Support for additional currencies may be added in future versions.

**Q: What happens to my funds if Vestro shuts down?**
Your funds are held in a smart contract on the Solana blockchain, not in Vestro's accounts. If Vestro ceases operations, the smart contract continues to function. Both parties retain the ability to authorize a release through the blockchain directly. Because the contract is open-source and audited, technical users can interact with it directly without the Vestro interface. For enterprise clients, Vestro provides an emergency access guide as part of onboarding.

**Q: Can I change the vault terms after the client has deposited?**
No. Vault terms are locked once the vault becomes Active. If you need to modify the arrangement, the existing vault must be closed (by mutual release back to the depositor) and a new vault created with updated terms.

**Q: How long does a deposit take to appear?**
Deposits on Solana typically confirm within 30 seconds. Vestro will update the vault status automatically once confirmation is received.

**Q: What are the minimum and maximum vault sizes?**
There is no formal minimum. Vestro is designed for commercial transactions; the fee structure makes very small amounts impractical. There is no maximum vault size. For vaults over 1,000,000 USDC, contact Vestro's enterprise team for dedicated support.

**Q: Can one party have multiple vaults with the same counterparty?**
Yes. Each vault is independent. You can run multiple concurrent vaults with the same counterparty — for example, one per project or one per retainer period.

**Q: Is there a mobile app?**
Vestro is accessible through any web browser, including on mobile devices. A native mobile app is on the product roadmap.

**Q: Do I owe taxes on the yield I receive?**
Vestro does not provide tax advice. Yield received may be taxable income in your jurisdiction. Consult your accountant or tax advisor. Vestro provides downloadable transaction histories that can be used for tax reporting.

---

## 13. Glossary

**Beneficiary**
The party designated to receive funds from a vault upon release. Typically the service provider or payee.

**Blockchain**
A public, permanent, tamper-resistant record of transactions maintained by a decentralized network of computers. Vestro is built on the Solana blockchain.

**Depositor**
The party who places funds into a vault. Typically the client or payor.

**Gas / Transaction Fee**
A small fee paid to the Solana network to process a transaction. On Solana, these are typically less than $0.01. Vestro does not collect or profit from transaction fees.

**Multisig**
Short for "multiple signatures." A transaction that requires authorization from more than one party before it executes. Vestro uses two-party multisig: both the depositor and the beneficiary must approve any release.

**Non-Custodial**
A system design in which no intermediary holds the user's funds. In Vestro, a smart contract holds funds — not Vestro the company.

**Private Key**
A cryptographic secret that controls access to a blockchain wallet. Whoever holds the private key controls the wallet. Never share your private key.

**Recovery Phrase (Seed Phrase)**
A series of 12 or 24 words that can regenerate your wallet's private key. Store it offline, in a secure location. If you lose your recovery phrase and your device, your wallet cannot be recovered.

**Release**
The action of transferring USDC from a vault to the beneficiary's wallet. Requires authorization from both parties.

**Smart Contract**
A program that runs on a blockchain and executes automatically when defined conditions are met. Vestro's vault logic is implemented as a smart contract on Solana. It cannot be altered, overridden, or stopped by Vestro.

**Solana**
A high-performance public blockchain known for fast transaction speeds and low fees. Vestro is built on Solana.

**USDC**
USD Coin. A digital currency issued by Circle that is pegged 1:1 to the US dollar. Used by Vestro as the sole transaction currency.

**Vault**
The primary unit of Vestro. A vault is a single escrow arrangement between two named parties, holding a defined amount of USDC, with release contingent on mutual authorization.

**Wallet**
Software that stores a user's private key and enables them to send, receive, and sign transactions on a blockchain. Vestro supports Phantom and other standard Solana wallets.

**Yield**
Interest earned on deposited USDC while it is held in an Active vault. Yield is variable and goes to the depositor by default unless vault terms specify otherwise.

---

*Vestro User Manual — Version 1.0*
*For support, visit vestro.app/help or contact support@vestro.app*

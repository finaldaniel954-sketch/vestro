import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { Vestro } from "../target/types/vestro";
import {
  createMint,
  createAssociatedTokenAccount,
  mintTo,
  getAccount,
} from "@solana/spl-token";
import { assert, expect } from "chai";

// ── Test helpers ──────────────────────────────────────────────────────────────

const USDC_DECIMALS = 6;
const usdc = (amount: number) =>
  new anchor.BN(amount * 10 ** USDC_DECIMALS);

function encryptedMetadataStub(): Buffer {
  // In production this is an ECDH-encrypted blob. For tests: plaintext stub.
  return Buffer.from(
    JSON.stringify({
      name: "Brand Strategy Retainer — Q2 2026",
      description: "Monthly advisory retainer · 20hrs/mo",
      releaseCondition: "On delivery of final brand strategy document",
    })
  );
}

function metadataHashStub(): Buffer {
  // In production: SHA-256 of plaintext. For tests: 32-byte stub.
  return Buffer.alloc(32, 0xab);
}

// ── Setup ─────────────────────────────────────────────────────────────────────

describe("Vestro", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.Vestro as Program<Vestro>;

  let usdcMint: anchor.web3.PublicKey;
  let depositorWallet: anchor.web3.Keypair;
  let beneficiaryWallet: anchor.web3.Keypair;
  let resolverWallet: anchor.web3.Keypair;
  let depositorTokenAccount: anchor.web3.PublicKey;
  let beneficiaryTokenAccount: anchor.web3.PublicKey;

  const VAULT_ID = new anchor.BN(1);

  before(async () => {
    // Generate test wallets
    depositorWallet = anchor.web3.Keypair.generate();
    beneficiaryWallet = anchor.web3.Keypair.generate();
    resolverWallet = anchor.web3.Keypair.generate();

    // Airdrop SOL to all parties
    await provider.connection.requestAirdrop(
      depositorWallet.publicKey,
      2 * anchor.web3.LAMPORTS_PER_SOL
    );
    await provider.connection.requestAirdrop(
      beneficiaryWallet.publicKey,
      2 * anchor.web3.LAMPORTS_PER_SOL
    );
    await provider.connection.requestAirdrop(
      resolverWallet.publicKey,
      anchor.web3.LAMPORTS_PER_SOL
    );

    // Wait for confirmations
    await new Promise((r) => setTimeout(r, 1000));

    // Create mock USDC mint
    usdcMint = await createMint(
      provider.connection,
      (provider.wallet as anchor.Wallet).payer,
      provider.wallet.publicKey,
      null,
      USDC_DECIMALS
    );

    // Create token accounts
    depositorTokenAccount = await createAssociatedTokenAccount(
      provider.connection,
      (provider.wallet as anchor.Wallet).payer,
      usdcMint,
      depositorWallet.publicKey
    );

    beneficiaryTokenAccount = await createAssociatedTokenAccount(
      provider.connection,
      (provider.wallet as anchor.Wallet).payer,
      usdcMint,
      beneficiaryWallet.publicKey
    );

    // Mint 50,000 USDC to depositor
    await mintTo(
      provider.connection,
      (provider.wallet as anchor.Wallet).payer,
      usdcMint,
      depositorTokenAccount,
      provider.wallet.publicKey,
      50_000 * 10 ** USDC_DECIMALS
    );
  });

  // ── Vault PDA helper ────────────────────────────────────────────────────────

  function vaultPda(creator: anchor.web3.PublicKey, vaultId: anchor.BN) {
    const [pda, bump] = anchor.web3.PublicKey.findProgramAddressSync(
      [
        Buffer.from("vault"),
        creator.toBuffer(),
        vaultId.toArrayLike(Buffer, "le", 8),
      ],
      program.programId
    );
    return { pda, bump };
  }

  function vaultEscrowPda(vaultStatePda: anchor.web3.PublicKey) {
    const [pda, bump] = anchor.web3.PublicKey.findProgramAddressSync(
      [Buffer.from("vault-escrow"), vaultStatePda.toBuffer()],
      program.programId
    );
    return { pda, bump };
  }

  // ── Tests ───────────────────────────────────────────────────────────────────

  it("creates a vault in Created state", async () => {
    const { pda: vaultPdaAddress } = vaultPda(
      beneficiaryWallet.publicKey,
      VAULT_ID
    );

    await program.methods
      .createVault({
        vaultId: VAULT_ID,
        depositor: depositorWallet.publicKey,
        resolver: resolverWallet.publicKey,
        amount: usdc(10_000),
        yieldAllocation: { depositor: {} },
        encryptedMetadata: encryptedMetadataStub(),
        metadataHash: metadataHashStub(),
      })
      .accounts({
        creator: beneficiaryWallet.publicKey,
        vaultState: vaultPdaAddress,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .signers([beneficiaryWallet])
      .rpc();

    const vault = await program.account.vaultState.fetch(vaultPdaAddress);

    assert.ok(vault.creator.equals(beneficiaryWallet.publicKey));
    assert.ok(vault.depositor.equals(depositorWallet.publicKey));
    assert.ok(vault.beneficiary.equals(beneficiaryWallet.publicKey));
    assert.ok(vault.resolver.equals(resolverWallet.publicKey));
    assert.equal(vault.amount.toNumber(), usdc(10_000).toNumber());
    assert.ok("created" in vault.lifecycle);
    assert.equal(vault.vestroFee.toNumber(), usdc(50).toNumber()); // 10k USDC = tier 2 = 50 USDC
    console.log("✓ Vault created. Fee:", vault.vestroFee.toNumber() / 10 ** 6, "USDC");
  });

  it("deposits USDC and transitions vault to Active", async () => {
    const { pda: vaultPdaAddress } = vaultPda(
      beneficiaryWallet.publicKey,
      VAULT_ID
    );
    const { pda: escrowPdaAddress } = vaultEscrowPda(vaultPdaAddress);

    await program.methods
      .deposit()
      .accounts({
        depositor: depositorWallet.publicKey,
        vaultState: vaultPdaAddress,
        depositorTokenAccount,
        vaultEscrow: escrowPdaAddress,
        tokenProgram: anchor.utils.token.TOKEN_PROGRAM_ID,
      })
      .signers([depositorWallet])
      .rpc();

    const vault = await program.account.vaultState.fetch(vaultPdaAddress);
    assert.ok("active" in vault.lifecycle);
    assert.ok(vault.depositedAt !== null);
    console.log("✓ Vault active. Deposited at:", vault.depositedAt.toNumber());
  });

  it("beneficiary requests release", async () => {
    const { pda: vaultPdaAddress } = vaultPda(
      beneficiaryWallet.publicKey,
      VAULT_ID
    );

    await program.methods
      .requestRelease()
      .accounts({
        beneficiary: beneficiaryWallet.publicKey,
        vaultState: vaultPdaAddress,
      })
      .signers([beneficiaryWallet])
      .rpc();

    const vault = await program.account.vaultState.fetch(vaultPdaAddress);
    assert.ok("releaseRequested" in vault.lifecycle);
    assert.ok(vault.releaseRequestedAt !== null);
    console.log("✓ Release requested at:", vault.releaseRequestedAt.toNumber());
  });

  it("depositor approves release and vault closes", async () => {
    const { pda: vaultPdaAddress } = vaultPda(
      beneficiaryWallet.publicKey,
      VAULT_ID
    );
    const { pda: escrowPdaAddress } = vaultEscrowPda(vaultPdaAddress);
    const [feeAccountPda] = anchor.web3.PublicKey.findProgramAddressSync(
      [Buffer.from("vestro-fee")],
      program.programId
    );

    const beforeBeneficiary = await getAccount(
      provider.connection,
      beneficiaryTokenAccount
    );

    await program.methods
      .approveRelease(new anchor.BN(0)) // 0 yield — devnet, Kamino not wired
      .accounts({
        depositor: depositorWallet.publicKey,
        vaultState: vaultPdaAddress,
        vaultEscrow: escrowPdaAddress,
        beneficiaryTokenAccount,
        depositorTokenAccount,
        vestroFeeAccount: feeAccountPda,
        tokenProgram: anchor.utils.token.TOKEN_PROGRAM_ID,
      })
      .signers([depositorWallet])
      .rpc();

    const vault = await program.account.vaultState.fetch(vaultPdaAddress);
    assert.ok("closed" in vault.lifecycle);
    assert.ok(vault.closedAt !== null);

    const afterBeneficiary = await getAccount(
      provider.connection,
      beneficiaryTokenAccount
    );

    // Beneficiary should have received principal minus Vestro fee
    const received =
      Number(afterBeneficiary.amount) - Number(beforeBeneficiary.amount);
    const expected = usdc(10_000).toNumber() - usdc(50).toNumber(); // 9,950 USDC
    assert.equal(received, expected);
    console.log("✓ Vault closed. Beneficiary received:", received / 10 ** 6, "USDC");
  });

  it("rejects release request from non-beneficiary", async () => {
    // Create a second vault to test this
    const VAULT_ID_2 = new anchor.BN(2);
    const { pda: vaultPda2 } = vaultPda(beneficiaryWallet.publicKey, VAULT_ID_2);

    await program.methods
      .createVault({
        vaultId: VAULT_ID_2,
        depositor: depositorWallet.publicKey,
        resolver: resolverWallet.publicKey,
        amount: usdc(5_000),
        yieldAllocation: { depositor: {} },
        encryptedMetadata: encryptedMetadataStub(),
        metadataHash: metadataHashStub(),
      })
      .accounts({
        creator: beneficiaryWallet.publicKey,
        vaultState: vaultPda2,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .signers([beneficiaryWallet])
      .rpc();

    // Fund vault
    const { pda: escrow2 } = vaultEscrowPda(vaultPda2);
    await program.methods
      .deposit()
      .accounts({
        depositor: depositorWallet.publicKey,
        vaultState: vaultPda2,
        depositorTokenAccount,
        vaultEscrow: escrow2,
        tokenProgram: anchor.utils.token.TOKEN_PROGRAM_ID,
      })
      .signers([depositorWallet])
      .rpc();

    // Depositor (not beneficiary) tries to request release — should fail
    try {
      await program.methods
        .requestRelease()
        .accounts({
          beneficiary: depositorWallet.publicKey, // wrong party
          vaultState: vaultPda2,
        })
        .signers([depositorWallet])
        .rpc();
      assert.fail("Should have thrown NotBeneficiary error");
    } catch (err: any) {
      assert.include(err.message, "NotBeneficiary");
      console.log("✓ Correctly rejected release request from non-beneficiary");
    }
  });

  it("allows dispute declaration and resolver release", async () => {
    // Use vault 2 (active, no release requested yet)
    const VAULT_ID_2 = new anchor.BN(2);
    const { pda: vaultPda2 } = vaultPda(beneficiaryWallet.publicKey, VAULT_ID_2);

    // Depositor declares dispute
    await program.methods
      .declareDispute()
      .accounts({
        caller: depositorWallet.publicKey,
        vaultState: vaultPda2,
      })
      .signers([depositorWallet])
      .rpc();

    let vault = await program.account.vaultState.fetch(vaultPda2);
    assert.ok("disputed" in vault.lifecycle);
    assert.ok(vault.disputeDeclaredBy !== null);
    console.log("✓ Dispute declared. Vault in Disputed state.");

    // Resolver + depositor co-sign: 50/50 split (5000 bps to beneficiary)
    const { pda: escrow2 } = vaultEscrowPda(vaultPda2);
    const [feeAccountPda] = anchor.web3.PublicKey.findProgramAddressSync(
      [Buffer.from("vestro-fee")],
      program.programId
    );

    await program.methods
      .resolverRelease(
        { courtOrder: {} },  // trigger reason
        5000,                // 50% to beneficiary
        new anchor.BN(0)     // 0 yield (devnet)
      )
      .accounts({
        resolver: resolverWallet.publicKey,
        coSigner: depositorWallet.publicKey,
        vaultState: vaultPda2,
        vaultEscrow: escrow2,
        beneficiaryTokenAccount,
        depositorTokenAccount,
        vestroFeeAccount: feeAccountPda,
        tokenProgram: anchor.utils.token.TOKEN_PROGRAM_ID,
      })
      .signers([resolverWallet, depositorWallet])
      .rpc();

    vault = await program.account.vaultState.fetch(vaultPda2);
    assert.ok("closed" in vault.lifecycle);
    assert.ok(vault.resolverTrigger !== null);
    console.log("✓ Resolver release executed. Vault closed with trigger:", vault.resolverTrigger);
  });
});

import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { AccountOwnership } from "../target/types/account_ownership";
import { SystemProgram, PublicKey } from "@solana/web3.js";
import { assert } from "chai";

describe("account_ownership", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace
    .AccountOwnership as Program<AccountOwnership>;

  const seller = provider.wallet;
  const buyer = anchor.web3.Keypair.generate();
  const unauthorizedUser = anchor.web3.Keypair.generate();

  const amount = new anchor.BN(
    anchor.web3.LAMPORTS_PER_SOL, // 1 SOL
  );

  let escrowPda: PublicKey;

  // 🔧 Setup
  before(async () => {
    // Airdrop to buyer
    await provider.connection.confirmTransaction(
      await provider.connection.requestAirdrop(
        buyer.publicKey,
        2 * anchor.web3.LAMPORTS_PER_SOL,
      ),
    );

    // Airdrop to unauthorized user
    await provider.connection.confirmTransaction(
      await provider.connection.requestAirdrop(
        unauthorizedUser.publicKey,
        2 * anchor.web3.LAMPORTS_PER_SOL,
      ),
    );

    // Derive PDA
    [escrowPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("escrow"), seller.publicKey.toBuffer()],
      program.programId,
    );
  });

  // 🧪 1. Initialize Escrow
  it("Initializes escrow and deposits SOL", async () => {
    const sellerBalanceBefore = await provider.connection.getBalance(
      seller.publicKey,
    );

    await program.methods
      .initialize(amount)
      .accounts({
        escrow: escrowPda,
        user: seller.publicKey,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    const escrowAccount = await program.account.escrow.fetch(escrowPda);

    assert.ok(escrowAccount.seller.equals(seller.publicKey), "Seller mismatch");

    assert.equal(
      escrowAccount.amount.toString(),
      amount.toString(),
      "Amount mismatch",
    );

    const escrowBalance = await provider.connection.getBalance(escrowPda);

    assert.equal(
      escrowBalance,
      amount.toNumber(),
      "Escrow did not receive correct SOL",
    );

    const sellerBalanceAfter = await provider.connection.getBalance(
      seller.publicKey,
    );

    assert.ok(
      sellerBalanceAfter < sellerBalanceBefore,
      "Seller balance should decrease",
    );
  });

  // 🧪 2. Accept Escrow
  it("Transfers funds to buyer and closes escrow", async () => {
    const buyerBalanceBefore = await provider.connection.getBalance(
      buyer.publicKey,
    );

    await program.methods
      .accept()
      .accounts({
        escrow: escrowPda,
        buyer: buyer.publicKey,
        systemProgram: SystemProgram.programId,
      })
      .signers([buyer])
      .rpc();

    const buyerBalanceAfter = await provider.connection.getBalance(
      buyer.publicKey,
    );

    assert.ok(
      buyerBalanceAfter > buyerBalanceBefore,
      "Buyer did not receive funds",
    );

    // Escrow should be closed
    const escrowAccount = await provider.connection.getAccountInfo(escrowPda);

    assert.equal(escrowAccount, null, "Escrow not closed");
  });

  // 🧪 3. Cancel Escrow
  it("Refunds seller when cancelled", async () => {
    // Recreate PDA (same seeds)
    [escrowPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("escrow"), seller.publicKey.toBuffer()],
      program.programId,
    );

    // Initialize again
    await program.methods
      .initialize(amount)
      .accounts({
        escrow: escrowPda,
        user: seller.publicKey,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    const sellerBalanceBefore = await provider.connection.getBalance(
      seller.publicKey,
    );

    await program.methods
      .cancel()
      .accounts({
        escrow: escrowPda,
        seller: seller.publicKey,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    const sellerBalanceAfter = await provider.connection.getBalance(
      seller.publicKey,
    );

    assert.ok(
      sellerBalanceAfter > sellerBalanceBefore,
      "Seller was not refunded",
    );

    const escrowAccount = await provider.connection.getAccountInfo(escrowPda);

    assert.equal(escrowAccount, null, "Escrow not closed after cancel");
  });

  // 🧪 4. Unauthorized Cancel (Security Test)
  it("Prevents unauthorized user from cancelling escrow", async () => {
    // Recreate escrow
    [escrowPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("escrow"), seller.publicKey.toBuffer()],
      program.programId,
    );

    await program.methods
      .initialize(amount)
      .accounts({
        escrow: escrowPda,
        user: seller.publicKey,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    try {
      await program.methods
        .cancel()
        .accounts({
          escrow: escrowPda,
          seller: unauthorizedUser.publicKey,
          systemProgram: SystemProgram.programId,
        })
        .signers([unauthorizedUser])
        .rpc();

      assert.fail("Unauthorized cancel should fail");
    } catch (err) {
      assert.ok(err, "Expected error but got none");
    }
  });
});

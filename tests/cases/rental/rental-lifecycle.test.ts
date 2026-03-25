import * as anchor from "@coral-xyz/anchor";
import { Program, BN } from "@coral-xyz/anchor";
import { expect } from "chai";
import { Keypair, PublicKey } from "@solana/web3.js";
import { mintTo, createAccount, getAccount } from "@solana/spl-token";
import { VehicleRental } from "../../target/types/vehicle_rental";
import {
  findConfigPda,
  findRentalPda,
  setupMintAndAccounts,
  airdropSol,
} from "../../utils/helpers";

describe("Rental payment lifecycle", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.VehicleRental as Program<VehicleRental>;
  const admin = Keypair.generate();
  const renter = Keypair.generate();

  let mint: PublicKey;
  let feeVault: PublicKey;
  let rentalVault: PublicKey;
  let renterTokenAccount: PublicKey;
  let escrowTokenAccount: PublicKey;
  let configPda: PublicKey;

  const VEHICLE_ID = "CAR-UA-2024-001";
  const TOTAL_AMOUNT = new BN(1_000_000); // 1 USDC (6 decimals)

  before(async () => {
    await airdropSol(provider, admin.publicKey);
    await airdropSol(provider, renter.publicKey);

    // Create mint and token accounts
    const setup = await setupMintAndAccounts(
      provider,
      admin,
      admin.publicKey, // feeVault owner
      admin.publicKey  // rentalVault owner
    );
    mint = setup.mint;
    [feeVault, rentalVault] = setup.accounts;

    // Create renter's token account and fund it
    renterTokenAccount = await createAccount(
      provider.connection,
      admin,
      mint,
      renter.publicKey
    );
    await mintTo(
      provider.connection,
      admin,
      mint,
      renterTokenAccount,
      admin,
      5_000_000 // 5 USDC
    );

    // Create an escrow token account (owned by program/admin for now)
    escrowTokenAccount = await createAccount(
      provider.connection,
      admin,
      mint,
      admin.publicKey // will be delegated to rental PDA as authority
    );

    // Initialize config
    [configPda] = await findConfigPda(program.programId);
    await program.methods
      .initialize(250) // 2.5% fee
      .accounts({
        config: configPda,
        feeVault,
        rentalVault,
        initialMint: mint,
        admin: admin.publicKey,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .signers([admin])
      .rpc();
  });

  it("creates a rental payment and escrows tokens", async () => {
    const [rentalPda] = await findRentalPda(
      renter.publicKey,
      VEHICLE_ID,
      program.programId
    );

    const now = Math.floor(Date.now() / 1000);
    await program.methods
      .createRentalPayment({
        vehicleId: VEHICLE_ID,
        totalAmount: TOTAL_AMOUNT,
        rentalStart: new BN(now),
        rentalEnd: new BN(now + 86400), // 24h rental
      })
      .accounts({
        config: configPda,
        rentalPayment: rentalPda,
        tokenMint: mint,
        renterTokenAccount,
        escrowTokenAccount,
        renter: renter.publicKey,
        tokenProgram: anchor.utils.token.TOKEN_PROGRAM_ID,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .signers([renter])
      .rpc();

    const rental = await program.account.rentalPayment.fetch(rentalPda);
    expect(rental.status).to.deep.equal({ pending: {} });
    expect(rental.vehicleIdStr).to.equal(VEHICLE_ID);
    expect(rental.totalAmount.toNumber()).to.equal(TOTAL_AMOUNT.toNumber());

    // Fee = 2.5% of 1_000_000 = 25_000
    expect(rental.feeAmount.toNumber()).to.equal(25_000);
    expect(rental.netAmount.toNumber()).to.equal(975_000);

    console.log("✅ Rental created:", rentalPda.toBase58());
  });

  it("settles the rental payment and distributes tokens", async () => {
    const [rentalPda] = await findRentalPda(
      renter.publicKey,
      VEHICLE_ID,
      program.programId
    );

    const feeVaultBefore = await getAccount(provider.connection, feeVault);
    const rentalVaultBefore = await getAccount(
      provider.connection,
      rentalVault
    );

    await program.methods
      .settleRentalPayment()
      .accounts({
        config: configPda,
        rentalPayment: rentalPda,
        escrowTokenAccount,
        feeVault,
        rentalVault,
        settler: admin.publicKey,
        tokenProgram: anchor.utils.token.TOKEN_PROGRAM_ID,
      })
      .signers([admin])
      .rpc();

    const rental = await program.account.rentalPayment.fetch(rentalPda);
    expect(rental.status).to.deep.equal({ settled: {} });

    const feeVaultAfter = await getAccount(provider.connection, feeVault);
    const rentalVaultAfter = await getAccount(
      provider.connection,
      rentalVault
    );

    const feeReceived =
      Number(feeVaultAfter.amount) - Number(feeVaultBefore.amount);
    const netReceived =
      Number(rentalVaultAfter.amount) - Number(rentalVaultBefore.amount);

    expect(feeReceived).to.equal(25_000);
    expect(netReceived).to.equal(975_000);

    console.log(
      "✅ Rental settled. Fee vault received:",
      feeReceived,
      "Rental vault received:",
      netReceived
    );
  });

  it("cancels a rental and refunds the renter", async () => {
    // Create a fresh rental to cancel
    const CANCEL_VEHICLE_ID = "CAR-UA-2024-CANCEL";
    const [rentalPda] = await findRentalPda(
      renter.publicKey,
      CANCEL_VEHICLE_ID,
      program.programId
    );

    const now = Math.floor(Date.now() / 1000);
    await program.methods
      .createRentalPayment({
        vehicleId: CANCEL_VEHICLE_ID,
        totalAmount: new BN(500_000),
        rentalStart: new BN(now),
        rentalEnd: new BN(now + 3600),
      })
      .accounts({
        config: configPda,
        rentalPayment: rentalPda,
        tokenMint: mint,
        renterTokenAccount,
        escrowTokenAccount,
        renter: renter.publicKey,
        tokenProgram: anchor.utils.token.TOKEN_PROGRAM_ID,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .signers([renter])
      .rpc();

    const balanceBefore = (
      await getAccount(provider.connection, renterTokenAccount)
    ).amount;

    await program.methods
      .cancelRentalPayment()
      .accounts({
        rentalPayment: rentalPda,
        escrowTokenAccount,
        renterTokenAccount,
        renter: renter.publicKey,
        tokenProgram: anchor.utils.token.TOKEN_PROGRAM_ID,
      })
      .signers([renter])
      .rpc();

    const rental = await program.account.rentalPayment.fetch(rentalPda);
    expect(rental.status).to.deep.equal({ cancelled: {} });

    const balanceAfter = (
      await getAccount(provider.connection, renterTokenAccount)
    ).amount;
    const refunded = Number(balanceAfter) - Number(balanceBefore);
    expect(refunded).to.equal(500_000);

    console.log("✅ Rental cancelled. Refunded:", refunded, "tokens");
  });
});

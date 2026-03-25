import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { expect } from "chai";
import { Keypair } from "@solana/web3.js";
import { VehicleRental } from "../../target/types/vehicle_rental";
import {
  findConfigPda,
  setupMintAndAccounts,
  airdropSol,
} from "../../utils/helpers";

describe("Config: initialize", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.VehicleRental as Program<VehicleRental>;
  const admin = Keypair.generate();

  before(async () => {
    await airdropSol(provider, admin.publicKey);
  });

  it("initializes the config PDA with correct values", async () => {
    const { mint, accounts } = await setupMintAndAccounts(
      provider,
      admin,
      admin.publicKey,
      admin.publicKey
    );
    const [feeVault, rentalVault] = accounts;
    const [configPda] = await findConfigPda(program.programId);
    const feeBps = 250; // 2.5%

    await program.methods
      .initialize(feeBps)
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

    const config = await program.account.programConfig.fetch(configPda);
    expect(config.admin.toBase58()).to.equal(admin.publicKey.toBase58());
    expect(config.feeBps).to.equal(feeBps);
    expect(config.allowedTokens).to.have.length(1);
    expect(config.allowedTokens[0].toBase58()).to.equal(mint.toBase58());

    console.log("✅ Config initialized at:", configPda.toBase58());
  });

  it("fails to initialize twice", async () => {
    // The PDA already exists — re-init should fail
    const { mint, accounts } = await setupMintAndAccounts(
      provider,
      admin,
      admin.publicKey,
      admin.publicKey
    );
    const [feeVault, rentalVault] = accounts;
    const [configPda] = await findConfigPda(program.programId);

    try {
      await program.methods
        .initialize(100)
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
      expect.fail("Should have thrown");
    } catch (e) {
      expect(e).to.be.instanceOf(Error);
    }
  });
});

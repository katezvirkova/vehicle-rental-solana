import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import {
  createMint,
  createAccount,
  mintTo,
  getAccount,
} from "@solana/spl-token";
import { PublicKey, Keypair, SystemProgram } from "@solana/web3.js";

export const CONFIG_SEED = Buffer.from("config");
export const RENTAL_SEED = Buffer.from("rental");

export function hashVehicleId(vehicleId: string): Buffer {
  const bytes = Buffer.from(vehicleId, "utf8");
  const result = Buffer.alloc(32, 0);
  for (let i = 0; i < Math.min(bytes.length, 32); i++) {
    result[i] = bytes[i];
  }
  for (let i = 32; i < bytes.length; i++) {
    result[i % 32] ^= bytes[i];
  }
  return result;
}

export async function findConfigPda(
  programId: PublicKey
): Promise<[PublicKey, number]> {
  return PublicKey.findProgramAddressSync([CONFIG_SEED], programId);
}

export async function findRentalPda(
  renter: PublicKey,
  vehicleId: string,
  programId: PublicKey
): Promise<[PublicKey, number]> {
  const vehicleHash = hashVehicleId(vehicleId);
  return PublicKey.findProgramAddressSync(
    [RENTAL_SEED, renter.toBuffer(), vehicleHash],
    programId
  );
}

export async function setupMintAndAccounts(
  provider: anchor.AnchorProvider,
  payer: Keypair,
  ...owners: PublicKey[]
): Promise<{ mint: PublicKey; accounts: PublicKey[] }> {
  const mint = await createMint(
    provider.connection,
    payer,
    payer.publicKey,
    null,
    6 // 6 decimals like USDC
  );

  const accounts: PublicKey[] = [];
  for (const owner of owners) {
    const ata = await createAccount(provider.connection, payer, mint, owner);
    accounts.push(ata);
  }

  return { mint, accounts };
}

export async function airdropSol(
  provider: anchor.AnchorProvider,
  to: PublicKey,
  lamports: number = 2_000_000_000
): Promise<void> {
  const sig = await provider.connection.requestAirdrop(to, lamports);
  await provider.connection.confirmTransaction(sig);
}

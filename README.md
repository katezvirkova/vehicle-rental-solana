# Vehicle Rental Payment Program

Solana Anchor program for vehicle rental payments with escrow, fee splitting, and cancellation support.

Inspired by the NomadZ hotel booking pattern — adapted for vehicle rentals.

## Program Architecture

```
programs/vehicle_rental/src/
├── lib.rs                          # Program entrypoint & instruction dispatch
├── constants/
│   └── seeds.rs                    # PDA seeds, fee limits, BPS denominator
├── errors/
│   ├── config_errors.rs            # Config-related error codes
│   └── rental_errors.rs            # Rental payment error codes
├── state/
│   ├── config/config.rs            # ProgramConfig account (admin, vaults, fee, tokens)
│   └── rental/
│       ├── rental.rs               # RentalPayment account
│       └── status.rs               # RentalStatus enum (Pending | Settled | Cancelled)
└── instructions/
    ├── config/
    │   ├── initialize.rs           # initialize — init config PDA
    │   └── update_config.rs        # update_config — update admin/vaults/fee/tokens
    └── rental/
        ├── create_rental_payment.rs  # create_rental_payment — lock tokens in escrow
        ├── settle_rental_payment.rs  # settle_rental_payment — pay out vaults
        └── cancel_rental_payment.rs  # cancel_rental_payment — refund renter

tests/
├── pipeline.ts                     # Sequential test runner
└── cases/
    ├── config/initialize.test.ts   # Config init tests
    └── rental/rental-lifecycle.test.ts  # Full rental lifecycle tests
```

## Rental Flow

```
 Renter                  Program                    Admin
   │                        │                         │
   │── create_rental ──────>│ Lock tokens in escrow   │
   │                        │                         │
   │   (wants to cancel?)   │                         │
   │── cancel_rental ──────>│ Refund full amount ────>│ renter token account
   │                        │                         │
   │   (rental confirmed)   │                         │
   │                        │<── settle_rental ───────│
   │                        │ fee_amount ────────────>│ fee_vault
   │                        │ net_amount ────────────>│ rental_vault
```

## Getting Started

### Prerequisites

- Rust: `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`
- Solana CLI 1.18+: [docs.solana.com](https://docs.solana.com/cli/install-solana-cli-tools)
- Anchor 0.29.0:
  ```
  cargo install --git https://github.com/coral-xyz/anchor avm --locked --force
  avm install 0.29.0 && avm use 0.29.0
  ```
- Node.js 18+

### Install JS dependencies

```bash
yarn install
```

### Build

```bash
anchor build
```

After the first build, copy the generated program ID from `target/deploy/vehicle_rental-keypair.json` and update it in:
- `Anchor.toml` → `[programs.localnet]` and `[programs.devnet]`
- `programs/vehicle_rental/src/lib.rs` → `declare_id!(...)`

Then rebuild:
```bash
anchor build
```

### Localnet

```bash
# Terminal 1 — start validator
solana-test-validator -r

# Terminal 2 — deploy & test
anchor deploy
anchor test --skip-local-validator
```

### Devnet

```bash
solana config set --url devnet
solana airdrop 4
anchor build
anchor deploy
anchor test
```

## Key Design Decisions

| Feature | Detail |
|---|---|
| Escrow | Tokens locked in a program-controlled token account on `create_rental_payment` |
| Fee split | Calculated at creation time using `fee_bps` from config (basis points) |
| Cancellation | Full refund, only by the renter, only while `Pending` |
| Settlement | Admin-only, distributes fee to `fee_vault` and net to `rental_vault` |
| Token allowlist | Config holds up to 5 SPL token mints; rejects unknown mints |
| Vehicle ID | Stored as a string (max 64 chars) + deterministic 32-byte hash for PDA seed |

## Troubleshooting

**"Program ID was not as expected"** — Update `declare_id!` and `Anchor.toml` with the deployed program ID and rebuild.

**"Insufficient funds"** — Run `solana airdrop 4` to top up your wallet.

**Token account ownership errors** — Make sure the escrow token account's authority is properly set before calling `settle` or `cancel`.

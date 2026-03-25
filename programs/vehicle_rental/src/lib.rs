use anchor_lang::prelude::*;

pub mod constants;
pub mod errors;
pub mod instructions;
pub mod state;

use instructions::config::*;
use instructions::rental::*;

declare_id!("VehRnt1111111111111111111111111111111111111");

#[program]
pub mod vehicle_rental {
    use super::*;

    // ── Config instructions ──────────────────────────────────────────────────
    /// Initializes the global program config (admin, fee vault, allowed tokens).
    pub fn initialize(ctx: Context<Initialize>, fee_bps: u16) -> Result<()> {
        instructions::config::initialize::handler(ctx, fee_bps)
    }

    /// Updates the config (admin, vaults, fee rate, allowed tokens).
    pub fn update_config(ctx: Context<UpdateConfig>, params: UpdateConfigParams) -> Result<()> {
        instructions::config::update_config::handler(ctx, params)
    }

    // ── Rental payment instructions ──────────────────────────────────────────
    /// Creates a new rental payment PDA with vehicle/renter details.
    pub fn create_rental_payment(
        ctx: Context<CreateRentalPayment>,
        params: CreateRentalParams,
    ) -> Result<()> {
        instructions::rental::create_rental_payment::handler(ctx, params)
    }

    /// Transfers tokens to vaults and marks the rental as Settled.
    pub fn settle_rental_payment(ctx: Context<SettleRentalPayment>) -> Result<()> {
        instructions::rental::settle_rental_payment::handler(ctx)
    }

    /// Cancels a pending rental and refunds the renter.
    pub fn cancel_rental_payment(ctx: Context<CancelRentalPayment>) -> Result<()> {
        instructions::rental::cancel_rental_payment::handler(ctx)
    }
}

use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, Token, TokenAccount, Transfer};
use crate::constants::{CONFIG_SEED, RENTAL_SEED, BPS_DENOMINATOR};
use crate::errors::{ConfigError, RentalError};
use crate::state::config::ProgramConfig;
use crate::state::rental::{RentalPayment, RentalStatus};

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct CreateRentalParams {
    /// Human-readable vehicle ID (max 64 chars)
    pub vehicle_id: String,
    /// Total payment amount in token base units
    pub total_amount: u64,
    /// Rental period start (Unix timestamp)
    pub rental_start: i64,
    /// Rental period end (Unix timestamp)
    pub rental_end: i64,
}

/// Creates a RentalPayment PDA and escrows the renter's tokens into the program.
pub fn handler(ctx: Context<CreateRentalPayment>, params: CreateRentalParams) -> Result<()> {
    require!(!params.vehicle_id.is_empty(), RentalError::EmptyVehicleId);
    require!(params.total_amount > 0, RentalError::ZeroAmount);
    require!(
        params.rental_end > params.rental_start,
        RentalError::InvalidPeriod
    );

    let config = &ctx.accounts.config;

    // Verify the token mint is on the allowlist
    require!(
        config.allowed_tokens.contains(&ctx.accounts.token_mint.key()),
        ConfigError::TokenNotAllowed
    );

    // Calculate fee split
    let fee_amount = (params.total_amount as u128)
        .checked_mul(config.fee_bps as u128)
        .and_then(|v| v.checked_div(BPS_DENOMINATOR as u128))
        .ok_or(RentalError::Overflow)? as u64;

    let net_amount = params
        .total_amount
        .checked_sub(fee_amount)
        .ok_or(RentalError::Overflow)?;

    // Hash vehicle_id to 32-byte seed
    let vehicle_id_hash = hash_vehicle_id(&params.vehicle_id);

    let now = Clock::get()?.unix_timestamp;

    // Populate rental account
    let rental = &mut ctx.accounts.rental_payment;
    rental.renter = ctx.accounts.renter.key();
    rental.vehicle_id = vehicle_id_hash;
    rental.vehicle_id_str = params.vehicle_id.clone();
    rental.token_mint = ctx.accounts.token_mint.key();
    rental.total_amount = params.total_amount;
    rental.fee_amount = fee_amount;
    rental.net_amount = net_amount;
    rental.rental_start = params.rental_start;
    rental.rental_end = params.rental_end;
    rental.status = RentalStatus::Pending;
    rental.created_at = now;
    rental.updated_at = now;
    rental.bump = ctx.bumps.rental_payment;

    // Transfer total_amount from renter → escrow token account
    let transfer_ctx = CpiContext::new(
        ctx.accounts.token_program.to_account_info(),
        Transfer {
            from: ctx.accounts.renter_token_account.to_account_info(),
            to: ctx.accounts.escrow_token_account.to_account_info(),
            authority: ctx.accounts.renter.to_account_info(),
        },
    );
    token::transfer(transfer_ctx, params.total_amount)?;

    msg!(
        "Rental created. Vehicle: {}, Amount: {}, Fee: {}, Net: {}",
        params.vehicle_id,
        params.total_amount,
        fee_amount,
        net_amount
    );
    Ok(())
}

/// Simple deterministic hash of a vehicle ID string to 32 bytes.
fn hash_vehicle_id(vehicle_id: &str) -> [u8; 32] {
    let bytes = vehicle_id.as_bytes();
    let mut result = [0u8; 32];
    for (i, &b) in bytes.iter().enumerate().take(32) {
        result[i] = b;
    }
    // XOR-fold any extra bytes
    for (i, &b) in bytes.iter().enumerate().skip(32) {
        result[i % 32] ^= b;
    }
    result
}

#[derive(Accounts)]
#[instruction(params: CreateRentalParams)]
pub struct CreateRentalPayment<'info> {
    #[account(
        seeds = [CONFIG_SEED],
        bump = config.bump
    )]
    pub config: Account<'info, ProgramConfig>,

    #[account(
        init,
        payer = renter,
        space = RentalPayment::SPACE,
        seeds = [
            RENTAL_SEED,
            renter.key().as_ref(),
            &hash_vehicle_id_const(&params.vehicle_id)
        ],
        bump
    )]
    pub rental_payment: Account<'info, RentalPayment>,

    pub token_mint: Account<'info, Mint>,

    /// Renter's source token account
    #[account(
        mut,
        constraint = renter_token_account.owner == renter.key(),
        constraint = renter_token_account.mint == token_mint.key()
    )]
    pub renter_token_account: Account<'info, TokenAccount>,

    /// Escrow token account controlled by the rental_payment PDA
    #[account(
        mut,
        constraint = escrow_token_account.mint == token_mint.key()
    )]
    pub escrow_token_account: Account<'info, TokenAccount>,

    #[account(mut)]
    pub renter: Signer<'info>,

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

/// Const-compatible version for account seeds macro
pub fn hash_vehicle_id_const(vehicle_id: &str) -> [u8; 32] {
    let bytes = vehicle_id.as_bytes();
    let mut result = [0u8; 32];
    for (i, &b) in bytes.iter().enumerate().take(32) {
        result[i] = b;
    }
    for (i, &b) in bytes.iter().enumerate().skip(32) {
        result[i % 32] ^= b;
    }
    result
}

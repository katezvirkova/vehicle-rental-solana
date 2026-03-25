use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};
use crate::constants::{CONFIG_SEED, RENTAL_SEED};
use crate::errors::RentalError;
use crate::state::config::ProgramConfig;
use crate::state::rental::{RentalPayment, RentalStatus};

/// Transfers escrowed tokens to fee vault and rental vault, marks rental Settled.
/// Can be called by the admin or any authorized settler (here: admin only).
pub fn handler(ctx: Context<SettleRentalPayment>) -> Result<()> {
    let rental = &ctx.accounts.rental_payment;
    require!(
        rental.status == RentalStatus::Pending,
        RentalError::NotPending
    );

    let fee_amount = rental.fee_amount;
    let net_amount = rental.net_amount;
    let renter_key = rental.renter;
    let vehicle_id = rental.vehicle_id;
    let rental_bump = rental.bump;

    // PDA signer seeds for the rental_payment account
    let seeds: &[&[u8]] = &[
        RENTAL_SEED,
        renter_key.as_ref(),
        &vehicle_id,
        &[rental_bump],
    ];
    let signer_seeds = &[seeds];

    // Transfer fee_amount → fee_vault
    let fee_ctx = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        Transfer {
            from: ctx.accounts.escrow_token_account.to_account_info(),
            to: ctx.accounts.fee_vault.to_account_info(),
            authority: ctx.accounts.rental_payment.to_account_info(),
        },
        signer_seeds,
    );
    token::transfer(fee_ctx, fee_amount)?;

    // Transfer net_amount → rental_vault
    let rental_ctx = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        Transfer {
            from: ctx.accounts.escrow_token_account.to_account_info(),
            to: ctx.accounts.rental_vault.to_account_info(),
            authority: ctx.accounts.rental_payment.to_account_info(),
        },
        signer_seeds,
    );
    token::transfer(rental_ctx, net_amount)?;

    // Update status
    let rental = &mut ctx.accounts.rental_payment;
    rental.status = RentalStatus::Settled;
    rental.updated_at = Clock::get()?.unix_timestamp;

    msg!(
        "Rental settled. Fee: {}, Net: {}",
        fee_amount,
        net_amount
    );
    Ok(())
}

#[derive(Accounts)]
pub struct SettleRentalPayment<'info> {
    #[account(
        seeds = [CONFIG_SEED],
        bump = config.bump
    )]
    pub config: Account<'info, ProgramConfig>,

    #[account(
        mut,
        seeds = [
            RENTAL_SEED,
            rental_payment.renter.as_ref(),
            &rental_payment.vehicle_id
        ],
        bump = rental_payment.bump
    )]
    pub rental_payment: Account<'info, RentalPayment>,

    /// Escrow account holding the locked tokens
    #[account(
        mut,
        constraint = escrow_token_account.mint == rental_payment.token_mint
    )]
    pub escrow_token_account: Account<'info, TokenAccount>,

    /// Destination for fees
    #[account(
        mut,
        constraint = fee_vault.key() == config.fee_vault
    )]
    pub fee_vault: Account<'info, TokenAccount>,

    /// Destination for the rental payment (net)
    #[account(
        mut,
        constraint = rental_vault.key() == config.rental_vault
    )]
    pub rental_vault: Account<'info, TokenAccount>,

    /// Only the admin can settle
    #[account(constraint = settler.key() == config.admin)]
    pub settler: Signer<'info>,

    pub token_program: Program<'info, Token>,
}

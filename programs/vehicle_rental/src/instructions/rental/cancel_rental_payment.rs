use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};
use crate::constants::RENTAL_SEED;
use crate::errors::RentalError;
use crate::state::rental::{RentalPayment, RentalStatus};

/// Cancels a pending rental and returns all escrowed tokens to the renter.
/// Only the renter themselves can cancel.
pub fn handler(ctx: Context<CancelRentalPayment>) -> Result<()> {
    let rental = &ctx.accounts.rental_payment;

    require!(
        rental.status == RentalStatus::Pending,
        RentalError::NotPending
    );
    require!(
        ctx.accounts.renter.key() == rental.renter,
        RentalError::NotRenter
    );

    let total_amount = rental.total_amount;
    let renter_key = rental.renter;
    let vehicle_id = rental.vehicle_id;
    let rental_bump = rental.bump;

    let seeds: &[&[u8]] = &[
        RENTAL_SEED,
        renter_key.as_ref(),
        &vehicle_id,
        &[rental_bump],
    ];
    let signer_seeds = &[seeds];

    // Refund full amount back to renter
    let refund_ctx = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        Transfer {
            from: ctx.accounts.escrow_token_account.to_account_info(),
            to: ctx.accounts.renter_token_account.to_account_info(),
            authority: ctx.accounts.rental_payment.to_account_info(),
        },
        signer_seeds,
    );
    token::transfer(refund_ctx, total_amount)?;

    // Update status
    let rental = &mut ctx.accounts.rental_payment;
    rental.status = RentalStatus::Cancelled;
    rental.updated_at = Clock::get()?.unix_timestamp;

    msg!(
        "Rental cancelled. Refunded {} tokens to {}",
        total_amount,
        renter_key
    );
    Ok(())
}

#[derive(Accounts)]
pub struct CancelRentalPayment<'info> {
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

    #[account(
        mut,
        constraint = escrow_token_account.mint == rental_payment.token_mint
    )]
    pub escrow_token_account: Account<'info, TokenAccount>,

    /// Renter's token account to receive the refund
    #[account(
        mut,
        constraint = renter_token_account.owner == renter.key(),
        constraint = renter_token_account.mint == rental_payment.token_mint
    )]
    pub renter_token_account: Account<'info, TokenAccount>,

    pub renter: Signer<'info>,

    pub token_program: Program<'info, Token>,
}

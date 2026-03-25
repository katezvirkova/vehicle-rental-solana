use anchor_lang::prelude::*;
use anchor_spl::token::Mint;
use crate::constants::{CONFIG_SEED, MAX_FEE_BPS};
use crate::errors::ConfigError;
use crate::state::config::ProgramConfig;

/// Initializes the program-wide config PDA.
/// Can only be called once. The signer becomes the admin.
pub fn handler(ctx: Context<Initialize>, fee_bps: u16) -> Result<()> {
    require!(fee_bps <= MAX_FEE_BPS, ConfigError::FeeTooHigh);

    let config = &mut ctx.accounts.config;
    config.admin = ctx.accounts.admin.key();
    config.fee_vault = ctx.accounts.fee_vault.key();
    config.rental_vault = ctx.accounts.rental_vault.key();
    config.fee_bps = fee_bps;
    config.allowed_tokens = vec![ctx.accounts.initial_mint.key()];
    config.bump = ctx.bumps.config;

    msg!(
        "Config initialized. Admin: {}, Fee: {} bps",
        config.admin,
        config.fee_bps
    );
    Ok(())
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(
        init,
        payer = admin,
        space = ProgramConfig::SPACE,
        seeds = [CONFIG_SEED],
        bump
    )]
    pub config: Account<'info, ProgramConfig>,

    /// CHECK: This is just a token account pubkey stored in config
    pub fee_vault: UncheckedAccount<'info>,

    /// CHECK: This is just a token account pubkey stored in config
    pub rental_vault: UncheckedAccount<'info>,

    /// The first token mint to be allowed as payment
    pub initial_mint: Account<'info, Mint>,

    #[account(mut)]
    pub admin: Signer<'info>,

    pub system_program: Program<'info, System>,
}

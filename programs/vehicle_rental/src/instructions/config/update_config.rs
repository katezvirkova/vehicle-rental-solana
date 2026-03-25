use anchor_lang::prelude::*;
use crate::constants::{CONFIG_SEED, MAX_FEE_BPS, MAX_ALLOWED_TOKENS};
use crate::errors::ConfigError;
use crate::state::config::ProgramConfig;

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct UpdateConfigParams {
    pub new_admin: Option<Pubkey>,
    pub new_fee_vault: Option<Pubkey>,
    pub new_rental_vault: Option<Pubkey>,
    pub new_fee_bps: Option<u16>,
    pub add_token: Option<Pubkey>,
    pub remove_token: Option<Pubkey>,
}

/// Updates the global program config. Only the current admin can call this.
pub fn handler(ctx: Context<UpdateConfig>, params: UpdateConfigParams) -> Result<()> {
    let config = &mut ctx.accounts.config;

    require!(
        ctx.accounts.admin.key() == config.admin,
        ConfigError::Unauthorized
    );

    if let Some(new_admin) = params.new_admin {
        config.admin = new_admin;
        msg!("Admin updated to {}", new_admin);
    }

    if let Some(vault) = params.new_fee_vault {
        config.fee_vault = vault;
    }

    if let Some(vault) = params.new_rental_vault {
        config.rental_vault = vault;
    }

    if let Some(bps) = params.new_fee_bps {
        require!(bps <= MAX_FEE_BPS, ConfigError::FeeTooHigh);
        config.fee_bps = bps;
        msg!("Fee updated to {} bps", bps);
    }

    if let Some(mint) = params.add_token {
        require!(
            config.allowed_tokens.len() < MAX_ALLOWED_TOKENS,
            ConfigError::TooManyTokens
        );
        if !config.allowed_tokens.contains(&mint) {
            config.allowed_tokens.push(mint);
            msg!("Token {} added to allowlist", mint);
        }
    }

    if let Some(mint) = params.remove_token {
        config.allowed_tokens.retain(|&t| t != mint);
        msg!("Token {} removed from allowlist", mint);
    }

    Ok(())
}

#[derive(Accounts)]
pub struct UpdateConfig<'info> {
    #[account(
        mut,
        seeds = [CONFIG_SEED],
        bump = config.bump
    )]
    pub config: Account<'info, ProgramConfig>,

    pub admin: Signer<'info>,
}

use anchor_lang::prelude::*;
use crate::constants::{MAX_ALLOWED_TOKENS, CONFIG_SEED};

/// Global configuration account for the vehicle rental program.
///
/// PDA: ["config"]
#[account]
#[derive(Debug)]
pub struct ProgramConfig {
    /// The admin authority who can update this config
    pub admin: Pubkey,

    /// Token account that receives platform fees
    pub fee_vault: Pubkey,

    /// Token account that receives rental payments (net of fees)
    pub rental_vault: Pubkey,

    /// Platform fee in basis points (e.g. 250 = 2.5%)
    pub fee_bps: u16,

    /// List of SPL token mints accepted as payment
    pub allowed_tokens: Vec<Pubkey>,

    /// PDA bump for this config account
    pub bump: u8,
}

impl ProgramConfig {
    pub const SPACE: usize = 8          // discriminator
        + 32                            // admin
        + 32                            // fee_vault
        + 32                            // rental_vault
        + 2                             // fee_bps
        + 4 + (32 * MAX_ALLOWED_TOKENS) // allowed_tokens vec
        + 1;                            // bump

    pub fn seeds() -> Vec<Vec<u8>> {
        vec![CONFIG_SEED.to_vec()]
    }
}

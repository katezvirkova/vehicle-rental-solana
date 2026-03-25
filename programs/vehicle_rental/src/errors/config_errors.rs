use anchor_lang::prelude::*;

#[error_code]
pub enum ConfigError {
    #[msg("Caller is not the program admin")]
    Unauthorized,

    #[msg("Fee exceeds maximum allowed basis points")]
    FeeTooHigh,

    #[msg("Token mint is not on the allowed list")]
    TokenNotAllowed,

    #[msg("Allowed tokens list is full")]
    TooManyTokens,
}

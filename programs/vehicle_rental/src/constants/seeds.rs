/// Seed prefix for the global config PDA
pub const CONFIG_SEED: &[u8] = b"config";

/// Seed prefix for each rental payment PDA
pub const RENTAL_SEED: &[u8] = b"rental";

/// Maximum number of tokens allowed by config
pub const MAX_ALLOWED_TOKENS: usize = 5;

/// Maximum fee in basis points (50%)
pub const MAX_FEE_BPS: u16 = 5_000;

/// Basis-points denominator
pub const BPS_DENOMINATOR: u64 = 10_000;

use anchor_lang::prelude::*;
use crate::state::rental::RentalStatus;
use crate::constants::RENTAL_SEED;

/// Rental payment PDA storing all details about a single rental booking.
///
/// PDA: ["rental", renter, vehicle_id_hash]
#[account]
#[derive(Debug)]
pub struct RentalPayment {
    /// The renter's wallet pubkey
    pub renter: Pubkey,

    /// Unique vehicle identifier (hashed to 32 bytes for PDA seed)
    pub vehicle_id: [u8; 32],

    /// Human-readable vehicle ID string (up to 64 chars)
    pub vehicle_id_str: String,

    /// SPL token mint used for payment
    pub token_mint: Pubkey,

    /// Total amount to be paid (in token base units)
    pub total_amount: u64,

    /// Fee portion (calculated at creation time from config.fee_bps)
    pub fee_amount: u64,

    /// Net amount going to the rental vault (total - fee)
    pub net_amount: u64,

    /// Unix timestamp: start of the rental period
    pub rental_start: i64,

    /// Unix timestamp: end of the rental period
    pub rental_end: i64,

    /// Current status of this rental
    pub status: RentalStatus,

    /// When this account was created
    pub created_at: i64,

    /// When this was last updated
    pub updated_at: i64,

    /// PDA bump
    pub bump: u8,
}

impl RentalPayment {
    pub const SPACE: usize = 8      // discriminator
        + 32                        // renter
        + 32                        // vehicle_id hash
        + 4 + 64                    // vehicle_id_str
        + 32                        // token_mint
        + 8                         // total_amount
        + 8                         // fee_amount
        + 8                         // net_amount
        + 8                         // rental_start
        + 8                         // rental_end
        + 1                         // status enum
        + 8                         // created_at
        + 8                         // updated_at
        + 1;                        // bump

    pub fn seeds<'a>(renter: &'a Pubkey, vehicle_id: &'a [u8; 32]) -> Vec<Vec<u8>> {
        vec![
            RENTAL_SEED.to_vec(),
            renter.as_ref().to_vec(),
            vehicle_id.to_vec(),
        ]
    }
}

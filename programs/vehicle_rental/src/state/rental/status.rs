use anchor_lang::prelude::*;

/// Current lifecycle status of a rental payment.
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum RentalStatus {
    /// Payment account created, funds not yet transferred
    Pending,
    /// Funds transferred to vaults, rental confirmed
    Settled,
    /// Rental was cancelled before settlement, renter refunded
    Cancelled,
}

impl Default for RentalStatus {
    fn default() -> Self {
        RentalStatus::Pending
    }
}

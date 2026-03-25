use anchor_lang::prelude::*;

#[error_code]
pub enum RentalError {
    #[msg("Rental is not in Pending status")]
    NotPending,

    #[msg("Rental is already settled")]
    AlreadySettled,

    #[msg("Rental is already cancelled")]
    AlreadyCancelled,

    #[msg("Only the renter can cancel this rental")]
    NotRenter,

    #[msg("Rental amount must be greater than zero")]
    ZeroAmount,

    #[msg("Rental period end must be after start")]
    InvalidPeriod,

    #[msg("Vehicle ID must not be empty")]
    EmptyVehicleId,

    #[msg("Arithmetic overflow during fee calculation")]
    Overflow,
}

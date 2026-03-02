use anchor_lang::prelude::*;

#[error_code]
pub enum VaultError {
    #[msg("Unable to deposit that amount!")]
    InsufficientFunds,
    #[msg("Incorrect input try again!")]
    WrongInput
}

use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct Vault {
    pub creator: Pubkey,
    #[max_len(50)]
    pub num: String,
}

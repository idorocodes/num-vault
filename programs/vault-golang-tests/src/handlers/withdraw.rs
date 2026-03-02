use crate::error::VaultError;
use crate::state::Vault;
use anchor_lang::prelude::*;
use std::hash::{DefaultHasher, Hash, Hasher};
#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,
    #[account(
        mut,
        close = signer,
        seeds = [b"num_vault",vault.creator.as_ref()],
        bump

    )]
    pub vault: Account<'info, Vault>,
    pub system_program: Program<'info, System>,
}

impl<'info> Withdraw<'info> {
    pub fn withdraw(&self, num: u64) -> Result<()> {
        let mut s = DefaultHasher::new();
        num.hash(&mut s);
        let x = s.finish().to_string();

        require!(self.vault.num == x, VaultError::WrongInput);

        self.send_funds(self.vault.to_account_info().lamports())?;

        Ok(())
    }

    pub fn send_funds(&self, amt: u64) -> Result<()> {
        self.vault.sub_lamports(amt)?;
        self.signer.add_lamports(amt)?;

        Ok(())
    }
}

use std::hash::{DefaultHasher, Hash, Hasher};

use crate::state::Vault;
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,
    #[account(
        init_if_needed,
        payer = signer,
        space = 8 + Vault::INIT_SPACE,
        seeds = [b"num_vault",signer.key().as_ref()],
        bump

    )]
    pub vault: Account<'info, Vault>,
    pub system_program: Program<'info, System>,
}

 impl<'info> Initialize<'info> {
    pub fn init(&mut self, num: u64) -> Result<()> {
        let mut s = DefaultHasher::new();
        num.hash(&mut s);
        let x = s.finish().to_string();
        self.vault.creator = self.signer.key();
        self.vault.num = x;
        Ok(())
    }
}


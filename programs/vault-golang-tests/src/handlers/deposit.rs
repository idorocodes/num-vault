use anchor_lang::prelude::*;
use anchor_lang::system_program::{Transfer, transfer};
use  crate::state::Vault;
use crate::error::VaultError;


#[derive(Accounts)]
pub struct Deposit<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,
    #[account(
        mut,
        seeds = [b"num_vault",vault.creator.as_ref()],
        bump

    )]
    pub vault: Account<'info, Vault>,
    pub system_program: Program<'info, System>,
}

impl <'info>  Deposit<'info>{

    pub fn deposit (&self , amount:u64) -> Result<()>{

        require!(self.signer.lamports() >= amount , VaultError::InsufficientFunds);
    

        let cpi_accounts = Transfer{
            from : self.signer.to_account_info(),
            to : self.vault.to_account_info(),
        };
        let program = self.system_program.to_account_info();
        let cpi_ctx = CpiContext::new(program, cpi_accounts);
        
        transfer(cpi_ctx, amount)?;

        Ok(())
    }
}

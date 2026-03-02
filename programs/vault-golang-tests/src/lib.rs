use anchor_lang::prelude::*;

declare_id!("BWhbmK4MRpuS5L7cNEHp6NQvWitWSSVNdxWcZgHdgxL9");
mod handlers;
use handlers::*;
mod state;
pub use state::*;
mod error;
pub use error::*;
#[program]
pub mod vault_golang_tests {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, num: u64) -> Result<()> {
        ctx.accounts.init(num)
    }

    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        ctx.accounts.deposit(amount)
    }

    pub fn withdraw(ctx: Context<Withdraw>, num: u64) -> Result<()> {
        ctx.accounts.withdraw(num)
    }
}

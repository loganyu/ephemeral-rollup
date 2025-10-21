use anchor_lang::prelude::*;

use crate::state::User;

#[derive(Accounts)]
pub struct Close<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
    #[account(
        mut,
        close = authority,
        seeds = [b"user", authority.key().as_ref()],
        bump = user.bump,
    )]
    pub user: Box<Account<'info, User>>,
    pub system_program: Program<'info, System>,
}

impl<'info> Close<'info> {
    pub fn handler() -> Result<()> {
        Ok(())
    }
}

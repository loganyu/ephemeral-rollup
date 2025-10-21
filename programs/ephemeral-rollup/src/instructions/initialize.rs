use anchor_lang::prelude::*;

use crate::state::User;

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
    #[account(
        init,
        payer = authority,
        space = User::DISCRIMINATOR.len() + User::INIT_SPACE,
        seeds = [b"user", authority.key().as_ref()],
        bump
    )]
    pub user: Account<'info, User>,
    pub system_program: Program<'info, System>,
}

impl<'info> Initialize<'info> {
    pub fn handler(ctx: Context<Initialize>) -> Result<()> {
        let Initialize {
            authority, user, ..
        } = ctx.accounts;

        user.set_inner(User {
            authority: authority.key(),
            data: 0,
            bump: ctx.bumps.user,
        });

        Ok(())
    }
}

use anchor_lang::prelude::*;

use ephemeral_rollups_sdk::{anchor::commit, ephem::commit_and_undelegate_accounts};

use crate::{state::User};

#[commit]
#[derive(Accounts)]
pub struct Undelegate<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
    #[account(
        mut,
        seeds = [b"user", authority.key().as_ref()],
        bump = user.bump,
    )]
    pub user: Account<'info, User>,
}

impl<'info> Undelegate<'info> {
    pub fn handler(ctx: Context<Undelegate>) -> Result<()> {
        let Undelegate {
            authority,
            user,
            magic_context,
            magic_program,
        } = ctx.accounts;

        commit_and_undelegate_accounts(
            authority,
            vec![&user.to_account_info()],
            magic_context,
            magic_program,
        )?;

        Ok(())
    }
}

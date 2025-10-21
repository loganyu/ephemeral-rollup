use anchor_lang::prelude::*;
use ephemeral_rollups_sdk::{anchor::commit, ephem::commit_accounts};

use crate::state::User;

#[commit]
#[derive(Accounts)]
pub struct UpdateCommit<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
    #[account(
        mut,
        seeds = [b"user", authority.key().as_ref()],
        bump = user.bump,
    )]
    pub user: Account<'info, User>,
}

impl<'info> UpdateCommit<'info> {
    pub fn handler(ctx: Context<UpdateCommit>, new_data: u64) -> Result<()> {
        let UpdateCommit {
            authority,
            magic_context,
            magic_program,
            user,
        } = ctx.accounts;

        user.data = new_data;

        commit_accounts(
            &authority.to_account_info(),
            vec![&user.to_account_info()],
            magic_context,
            magic_program,
        )?;

        Ok(())
    }
}

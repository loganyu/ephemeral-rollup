use anchor_lang::prelude::*;
use ephemeral_rollups_sdk::{anchor::delegate, cpi::DelegateConfig};

use crate::state::User;

#[delegate]
#[derive(Accounts)]
pub struct Delegate<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
    #[account(
        mut,
        del,
        seeds = [b"user", authority.key().as_ref()],
        bump = user.bump,
    )]
    pub user: Account<'info, User>,
    /// CHECK: MagicBlock validator
    pub validator: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
}

impl<'info> Delegate<'info> {
    pub fn handler(ctx: Context<Delegate>) -> Result<()> {
        let authority = &ctx.accounts.authority;
        let validator = &ctx.accounts.validator;

        let user_seeds: &[&[u8]] = &[b"user", authority.key.as_ref()];

        ctx.accounts.delegate_user(
            authority,
            user_seeds,
            DelegateConfig {
                validator: Some(validator.key()),
                ..DelegateConfig::default()
            },
        )?;

        Ok(())
    }
}

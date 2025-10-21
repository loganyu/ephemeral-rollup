use anchor_lang::prelude::*;
use ephemeral_vrf_sdk::{consts::VRF_PROGRAM_IDENTITY, rnd::random_u64};

use crate::User;

#[derive(Accounts)]
pub struct ConsumeRandomness<'info> {
    #[account(address = VRF_PROGRAM_IDENTITY)]
    pub vrf_program_identity: Signer<'info>,
    #[account(mut)]
    pub user: Account<'info, User>,
}

impl<'info> ConsumeRandomness<'info> {
    pub fn handler(ctx: Context<ConsumeRandomness>, randomness: [u8; 32]) -> Result<()> {
        let rnd_u8 = random_u64(&randomness);

        let user = &mut ctx.accounts.user;
        user.data = rnd_u8 as u64;

        Ok(())
    }
}

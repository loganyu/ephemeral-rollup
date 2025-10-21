use anchor_lang::prelude::*;
use ephemeral_vrf_sdk::anchor::vrf;
use ephemeral_vrf_sdk::consts::DEFAULT_EPHEMERAL_QUEUE;
use ephemeral_vrf_sdk::types::SerializableAccountMeta;
use ephemeral_vrf_sdk::{
    consts::DEFAULT_QUEUE,
    instructions::{create_request_randomness_ix, RequestRandomnessParams},
};

use crate::{instruction, User, ID};

#[vrf]
#[derive(Accounts)]
pub struct RequestRandomness<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
    #[account(
        seeds = [b"user", authority.key().as_ref()],
        bump = user.bump
    )]
    pub user: Account<'info, User>,
    /// CHECK: MagicBlock default queue
    #[account(
        mut,
        constraint = oracle_queue.key() == DEFAULT_QUEUE || oracle_queue.key() == DEFAULT_EPHEMERAL_QUEUE @ InvalidQueueError::IncorrectQueue
    )]
    pub oracle_queue: UncheckedAccount<'info>,
}

impl<'info> RequestRandomness<'info> {
    pub fn handler(ctx: Context<RequestRandomness>, seed: u8) -> Result<()> {
        let authority = &ctx.accounts.authority;
        let oracle_queue = &ctx.accounts.oracle_queue;
        let user = &ctx.accounts.user;

        let ix = create_request_randomness_ix(RequestRandomnessParams {
            payer: authority.key(),
            oracle_queue: oracle_queue.key(),
            callback_program_id: ID,
            callback_discriminator: instruction::ConsumeRandomness::DISCRIMINATOR.to_vec(),
            caller_seed: [seed; 32],
            accounts_metas: Some(vec![SerializableAccountMeta {
                pubkey: user.key(),
                is_signer: false,
                is_writable: true,
            }]),
            ..Default::default()
        });

        ctx.accounts
            .invoke_signed_vrf(&authority.to_account_info(), &ix)?;

        Ok(())
    }
}

#[error_code]
pub enum InvalidQueueError {
    #[msg("Incorrect Queue")]
    IncorrectQueue,
}

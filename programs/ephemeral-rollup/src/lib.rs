#![allow(unexpected_cfgs)]
#![allow(deprecated)]

use anchor_lang::prelude::*;
use ephemeral_rollups_sdk::anchor::ephemeral;

pub mod instructions;
pub mod state;

pub use instructions::*;
pub use state::*;
declare_id!("CxJiF82NiV7wzdHHKndGRtA8gsYGYfFkQXjdbHnPJYnp");

#[ephemeral]
#[program]
pub mod ephemeral_rollup {
    use super::*;
    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        Initialize::handler(ctx)?;

        Ok(())
    }

    pub fn update(ctx: Context<Update>, new_data: u64) -> Result<()> {
        Update::handler(ctx, new_data)?;

        Ok(())
    }

    pub fn update_commit(ctx: Context<UpdateCommit>, new_data: u64) -> Result<()> {
        UpdateCommit::handler(ctx, new_data)?;

        Ok(())
    }

    pub fn delegate(ctx: Context<Delegate>) -> Result<()> {
        Delegate::handler(ctx)?;

        Ok(())
    }

    pub fn undelegate(ctx: Context<Undelegate>) -> Result<()> {
        Undelegate::handler(ctx)?;

        Ok(())
    }

    pub fn close(_ctx: Context<Close>) -> Result<()> {
        Close::handler()?;

        Ok(())
    }

    pub fn request_randomness(ctx: Context<RequestRandomness>, seed: u8) -> Result<()> {
        RequestRandomness::handler(ctx, seed)?;

        Ok(())
    }

    pub fn consume_randomness(ctx: Context<ConsumeRandomness>, randomness: [u8; 32]) -> Result<()> {
        ConsumeRandomness::handler(ctx, randomness)?;

        Ok(())
    }
}

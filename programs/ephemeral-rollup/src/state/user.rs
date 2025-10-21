use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct User {
    pub authority: Pubkey,
    pub data: u64,
    pub bump: u8,
}

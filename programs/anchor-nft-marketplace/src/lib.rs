#![allow(unexpected_cfgs, deprecated, ambiguous_glob_reexports)]
use anchor_lang::prelude::*;

pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;
declare_id!("BRNaQXC2eAZK7W7vw1xc7Mqkvfpw96G1Y2ydLAZREP9s");

pub use constants::*;
pub use instructions::*;
pub use state::*;
#[program]
pub mod anchor_nft_marketplace {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, name: String, fee: u16) -> Result<()> {
        ctx.accounts.initialize(name, fee, &ctx.bumps)
    }

    pub fn list(ctx: Context<List>, price: u64) -> Result<()> {
        ctx.accounts.create_listing(price, &ctx.bumps)
    }

    pub fn buy(ctx: Context<Buy>) -> Result<()> {
        ctx.accounts.send_sol()?;
        ctx.accounts.receive_nft()?;
        ctx.accounts.receive_rewards()
    }

    pub fn buy_with_token(ctx: Context<BuyWithToken>) -> Result<()> {
        ctx.accounts.pay_with_tokens()
    }

    pub fn delist(ctx: Context<Delist>) -> Result<()> {
        ctx.accounts.cancel_listing()
    }
}

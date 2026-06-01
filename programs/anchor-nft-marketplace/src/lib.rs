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
}

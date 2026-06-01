use anchor_lang::prelude::*;

declare_id!("BRNaQXC2eAZK7W7vw1xc7Mqkvfpw96G1Y2ydLAZREP9s");

#[program]
pub mod anchor_nft_marketplace {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}

#![allow(deprecated, unexpected_cfgs)]
use anchor_lang::prelude::*;
pub mod instructions;

use instructions::*;
declare_id!("DyPzV8bpmfC3srUTAEKQ8sZcBRxYp1AKxuwV8KPYS6TG");

#[program]
pub mod tuktuk_gpt_oracle {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}

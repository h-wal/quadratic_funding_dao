use anchor_lang::prelude::*;

mod instructions;
mod state;

use instructions::*;

declare_id!("Bva8e2D31oP5ZdLcsTTRohvbxh3HRXaT6PR4MrnZLCam");

#[program]
pub mod quadratic_funding_dao {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }

    pub fn init_dao(ctx: Context<InitDao>, name: String) -> Result<()> {
        instructions::init_dao(ctx, name)
    }

    pub fn init_proposal(ctx: Context<InitProposalContext>, metadata: String) -> Result<()> {
        instructions::init_proposal(ctx, metadata)
    }

    pub fn cast_vote(ctx: Context<CastVoteContext>, vote_type: u8) -> Result<()> {
        instructions::cast_vote(ctx, vote_type)
    }
}

#[derive(Accounts)]
pub struct Initialize {}

#[error_code]
pub enum ErrorCode {
    #[msg("Vote type must be 0 (no) or 1 (yes)")]
    InvalidVoteType,
    #[msg("Only the DAO authority can create proposals")]
    NotDaoAuthority,
}

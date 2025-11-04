use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, Token, TokenAccount, MintTo, Transfer};

declare_id!("CDRGvgcPFthxYtGRuMCiZoLhPhcubvdKfMmi5VYPMC1A");

#[program]
pub mod contracts {
    use super::*;

    /// Initialize the Gamba token mint
    pub fn initialize_token(ctx: Context<InitializeToken>) -> Result<()> {
        msg!("Gamba token mint initialized: {}", ctx.accounts.gamba_mint.key());
        Ok(())
    }

    /// Mint Gamba tokens to a user (for demo/testing purposes)
    pub fn mint_gamba_tokens(ctx: Context<MintGambaTokens>, amount: u64) -> Result<()> {
        let cpi_accounts = MintTo {
            mint: ctx.accounts.gamba_mint.to_account_info(),
            to: ctx.accounts.user_token_account.to_account_info(),
            authority: ctx.accounts.game_authority.to_account_info(),
        };
        let cpi_program = ctx.accounts.token_program.to_account_info();

        // Use PDA signer seeds for game_authority
        let seeds: &[&[u8]] = &[b"game_authority", &[ctx.bumps.game_authority]];
        let signer = &[seeds];
        let cpi_ctx = CpiContext::new_with_signer(cpi_program, cpi_accounts, signer);

        token::mint_to(cpi_ctx, amount)?;
        msg!("Minted {} Gamba tokens to user", amount);
        Ok(())
    }

    /// Initialize the game state
    pub fn initialize_game(ctx: Context<InitializeGame>, house_edge: u16) -> Result<()> {
        let game_state = &mut ctx.accounts.game_state;
        game_state.authority = ctx.accounts.authority.key();
        game_state.gamba_mint = ctx.accounts.gamba_mint.key();
        game_state.house_edge = house_edge; // e.g., 200 = 2%
        game_state.total_games = 0;
        game_state.bump = ctx.bumps.game_state;

        msg!("Game initialized with house edge: {}bps", house_edge);
        Ok(())
    }

    /// Place a bet and play the slot game
    pub fn play_slots(
        ctx: Context<PlaySlots>,
        wager: u64,
        bet_array: Vec<u8>, // Simplified bet array (multipliers)
    ) -> Result<()> {
        require!(wager > 0, GameError::InvalidWager);
        require!(bet_array.len() > 0, GameError::InvalidBetArray);

        let game_state = &mut ctx.accounts.game_state;
        let player_result = &mut ctx.accounts.player_result;

        // Transfer wager from player to game vault
        let cpi_accounts = Transfer {
            from: ctx.accounts.player_token_account.to_account_info(),
            to: ctx.accounts.game_vault.to_account_info(),
            authority: ctx.accounts.player.to_account_info(),
        };
        let cpi_program = ctx.accounts.token_program.to_account_info();
        let cpi_ctx = CpiContext::new(cpi_program, cpi_accounts);

        token::transfer(cpi_ctx, wager)?;

        // Simple RNG using recent blockhash (for demo - not production ready!)
        let clock = Clock::get()?;
        let random_seed = clock.unix_timestamp as u64;
        let random_value = random_seed % 100;

        // Determine outcome (simplified logic)
        // Pick a random multiplier from the bet array
        let bet_index = (random_value as usize) % bet_array.len();
        let multiplier = bet_array[bet_index];

        // Calculate payout (multiplier is in 1x, 2x, 3x, etc.)
        let payout = if multiplier > 0 {
            (wager as u128 * multiplier as u128 / 10) as u64 // Divide by 10 since we store 10 = 1x
        } else {
            0
        };

        // Store result
        player_result.player = ctx.accounts.player.key();
        player_result.wager = wager;
        player_result.multiplier = multiplier;
        player_result.payout = payout;
        player_result.timestamp = clock.unix_timestamp;
        player_result.bump = ctx.bumps.player_result;

        // If player won, transfer payout
        if payout > 0 {
            let bump = game_state.bump;
            let seeds: &[&[u8]] = &[
                b"game_state",
                &[bump],
            ];
            let signer = &[seeds];

            let cpi_accounts = Transfer {
                from: ctx.accounts.game_vault.to_account_info(),
                to: ctx.accounts.player_token_account.to_account_info(),
                authority: game_state.to_account_info(),
            };
            let cpi_program = ctx.accounts.token_program.to_account_info();
            let cpi_ctx = CpiContext::new_with_signer(cpi_program, cpi_accounts, signer);

            token::transfer(cpi_ctx, payout)?;
        }

        game_state.total_games += 1;

        msg!("Game result - Wager: {}, Multiplier: {}, Payout: {}", wager, multiplier, payout);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct InitializeToken<'info> {
    #[account(
        init,
        payer = payer,
        mint::decimals = 9,
        mint::authority = game_authority,
        mint::token_program = token_program,
    )]
    pub gamba_mint: Account<'info, Mint>,

    /// CHECK: This is the game authority PDA
    #[account(
        seeds = [b"game_authority"],
        bump,
    )]
    pub game_authority: UncheckedAccount<'info>,

    #[account(mut)]
    pub payer: Signer<'info>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

#[derive(Accounts)]
pub struct MintGambaTokens<'info> {
    #[account(mut)]
    pub gamba_mint: Account<'info, Mint>,

    #[account(
        mut,
        token::mint = gamba_mint,
    )]
    pub user_token_account: Account<'info, TokenAccount>,

    /// CHECK: This is the game authority PDA
    #[account(
        seeds = [b"game_authority"],
        bump,
    )]
    pub game_authority: UncheckedAccount<'info>,

    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct InitializeGame<'info> {
    #[account(
        init,
        payer = authority,
        space = 8 + GameState::INIT_SPACE,
        seeds = [b"game_state"],
        bump,
    )]
    pub game_state: Account<'info, GameState>,

    pub gamba_mint: Account<'info, Mint>,

    #[account(
        init,
        payer = authority,
        token::mint = gamba_mint,
        token::authority = game_state,
    )]
    pub game_vault: Account<'info, TokenAccount>,

    #[account(mut)]
    pub authority: Signer<'info>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

#[derive(Accounts)]
pub struct PlaySlots<'info> {
    #[account(
        mut,
        seeds = [b"game_state"],
        bump = game_state.bump,
    )]
    pub game_state: Account<'info, GameState>,

    #[account(
        mut,
        token::mint = game_state.gamba_mint,
        token::authority = game_state,
    )]
    pub game_vault: Account<'info, TokenAccount>,

    #[account(
        init,
        payer = player,
        space = 8 + PlayerResult::INIT_SPACE,
        seeds = [b"player_result", player.key().as_ref(), &game_state.total_games.to_le_bytes()],
        bump,
    )]
    pub player_result: Account<'info, PlayerResult>,

    #[account(
        mut,
        token::mint = game_state.gamba_mint,
    )]
    pub player_token_account: Account<'info, TokenAccount>,

    #[account(mut)]
    pub player: Signer<'info>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

#[account]
#[derive(InitSpace)]
pub struct GameState {
    pub authority: Pubkey,
    pub gamba_mint: Pubkey,
    pub house_edge: u16,      // in basis points (100 = 1%)
    pub total_games: u64,
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct PlayerResult {
    pub player: Pubkey,
    pub wager: u64,
    pub multiplier: u8,
    pub payout: u64,
    pub timestamp: i64,
    pub bump: u8,
}

#[error_code]
pub enum GameError {
    #[msg("Invalid wager amount")]
    InvalidWager,
    #[msg("Invalid bet array")]
    InvalidBetArray,
}

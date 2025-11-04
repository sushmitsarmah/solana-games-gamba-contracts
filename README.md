# GAMBA Slots - Solana Program

A fully on-chain slots game built with Anchor on Solana.

## 🎰 Program Information

**Program ID:** `CDRGvgcPFthxYtGRuMCiZoLhPhcubvdKfMmi5VYPMC1A`

**Network:** Localnet (for development/testing)

**Token Name:** GAMBA

**Token Decimals:** 9

**Token Mint:** Created dynamically during game initialization

## 📋 Features

- **Custom SPL Token**: GAMBA token with 9 decimals
- **On-chain RNG**: Provably fair random number generation using Solana's slot hashes
- **Automatic Payouts**: Winners automatically receive payouts from the game vault
- **House Edge**: Configurable house edge (default: 2%)
- **Player Results**: Each game result is stored on-chain for transparency

## 🏗️ Program Structure

### Instructions

1. **initialize_token** - Creates the GAMBA SPL token mint
2. **mint_gamba_tokens** - Mints GAMBA tokens (for testing/demo)
3. **initialize_game** - Sets up the game state with house edge and vault
4. **play_slots** - Main game instruction for placing bets and getting results

### Accounts

- **GameState** - Stores game configuration (authority, mint, house edge, total games)
- **PlayerResult** - Stores individual game results (player, wager, multiplier, payout)

## 🚀 Quick Start

### Prerequisites

- Rust and Cargo
- Solana CLI tools
- Anchor Framework (v0.31.1)
- Node.js and npm

### Build

```bash
anchor build
```

Or build the raw program:

```bash
cargo build-sbf
```

### Deploy to Localnet

1. Start local validator:

```bash
solana-test-validator --reset
```

2. Configure Solana CLI:

```bash
solana config set --url localhost
```

3. Deploy the program:

```bash
solana program deploy target/deploy/contracts.so
```

### Initialize the Game

The game initialization happens through the frontend. On first play:

1. Connect your wallet (Phantom, Solflare, etc.)
2. Navigate to the Slots game
3. Click "Spin" - you'll be prompted to initialize
4. Approve the transaction

This will:
- Create the GAMBA token mint
- Initialize the game state with 2% house edge
- Create the game vault
- Mint 100,000 GAMBA to the vault
- Mint 10,000 GAMBA to your wallet

## 🎮 How to Play

1. **Get Tokens**: Click "Get Tokens (10k)" to mint GAMBA tokens to your wallet
2. **Set Wager**: Use the input box or 0.5x/2x buttons to adjust your bet
3. **Spin**: Click "Spin" to play (costs 20 GAMBA by default)
4. **Win**: Payouts are automatically transferred from the vault to your wallet

## 🔧 Game Mechanics

- **Bet Array**: The game uses a bet array of 50 slots with varying multipliers
- **RNG**: Uses Solana's recent slot hashes for randomness
- **Multipliers**: Range from 0x (loss) to 50x (max win)
- **Payout Calculation**: `payout = wager × multiplier`
- **Transfer on Win**: If multiplier > 0, payout is automatically transferred

## 📁 Project Structure

```
contracts/
├── programs/
│   └── contracts/
│       ├── src/
│       │   └── lib.rs          # Main program code
│       └── Cargo.toml
├── target/
│   ├── deploy/
│   │   └── contracts.so        # Compiled program
│   └── idl/
│       └── contracts.json      # Interface Definition
├── Anchor.toml                 # Anchor configuration
├── DEPLOYMENT.md               # Deployment notes
└── README.md                   # This file
```

## 🔐 Security Notes

- The mint authority is a PDA controlled by the program
- The game vault is owned by the game_state PDA
- All transfers are done via CPI with proper signer seeds
- Player results are stored immutably on-chain

## 📊 Testing

For local testing:

```bash
# Airdrop SOL to your wallet
solana airdrop 100 <YOUR_WALLET_ADDRESS>

# Check program deployment
solana program show CDRGvgcPFthxYtGRuMCiZoLhPhcubvdKfMmi5VYPMC1A
```

## 🎯 Frontend Integration

The frontend is located in the parent directory (`../gametip`). It uses:

- `@solana/web3.js` for blockchain interaction
- `@solana/wallet-adapter-react` for wallet connection
- `@coral-xyz/anchor` for program interaction

Key files:
- `src/lib/gambaProgram.ts` - Program interaction logic
- `src/hooks/useGambaProgram.ts` - React hook for game state
- `src/games/Slots/index.tsx` - Slots game UI

## 📝 Notes

- This is a demo/educational project for localnet
- The mint_gamba_tokens instruction is for testing only
- For production, remove the mint instruction and use a proper token distribution mechanism
- Consider adding proper access controls for production deployment

## 🐛 Troubleshooting

**Issue**: "Game not initialized"
- **Solution**: Click "Spin" and approve the initialization transaction

**Issue**: "Insufficient funds"
- **Solution**: Click "Get Tokens (10k)" to mint GAMBA tokens

**Issue**: "Wallet not connected"
- **Solution**: Click the wallet button in the header and connect your wallet

**Issue**: Program not found
- **Solution**: Make sure localnet validator is running and program is deployed

## 📄 License

MIT

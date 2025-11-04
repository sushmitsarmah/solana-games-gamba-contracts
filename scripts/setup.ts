import * as anchor from "@coral-xyz/anchor";
import { Program, BN } from "@coral-xyz/anchor";
import { PublicKey, Keypair, SystemProgram, SYSVAR_RENT_PUBKEY } from "@solana/web3.js";
import { TOKEN_PROGRAM_ID, getAssociatedTokenAddress, createAssociatedTokenAccountInstruction } from "@solana/spl-token";
import idl from "../target/idl/contracts.json";

async function main() {
  // Configure the client
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const programIdStr = "CDRGvgcPFthxYtGRuMCiZoLhPhcubvdKfMmi5VYPMC1A";
  const programId = new PublicKey(programIdStr);

  // Update IDL with correct program ID
  const idlWithAddress = {
    ...idl,
    address: programIdStr
  };

  const program = new Program(idlWithAddress as any, provider);

  console.log("Program ID:", program.programId.toString());
  console.log("Wallet:", provider.wallet.publicKey.toString());

  // Derive PDAs
  const [gameAuthority] = PublicKey.findProgramAddressSync(
    [Buffer.from("game_authority")],
    program.programId
  );

  const [gameState] = PublicKey.findProgramAddressSync(
    [Buffer.from("game_state")],
    program.programId
  );

  // Generate a new mint keypair
  const gambaMint = Keypair.generate();

  console.log("\n=== Initializing Gamba Token ===");
  console.log("Gamba Mint:", gambaMint.publicKey.toString());
  console.log("Game Authority:", gameAuthority.toString());

  try {
    const tx = await program.methods
      .initializeToken()
      .accounts({
        gambaMint: gambaMint.publicKey,
        gameAuthority: gameAuthority,
        payer: provider.wallet.publicKey,
        tokenProgram: TOKEN_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
        rent: SYSVAR_RENT_PUBKEY,
      })
      .signers([gambaMint])
      .rpc();

    console.log("✅ Token initialized! Signature:", tx);
  } catch (err) {
    console.error("Error initializing token:", err);
    throw err;
  }

  // Create game vault
  console.log("\n=== Initializing Game ===");

  const gameVault = await getAssociatedTokenAddress(
    gambaMint.publicKey,
    gameState,
    true
  );

  try {
    const houseEdge = 200; // 2%
    const tx = await program.methods
      .initializeGame(houseEdge)
      .accounts({
        gameState: gameState,
        gambaMint: gambaMint.publicKey,
        gameVault: gameVault,
        authority: provider.wallet.publicKey,
        tokenProgram: TOKEN_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
        rent: SYSVAR_RENT_PUBKEY,
      })
      .rpc();

    console.log("✅ Game initialized! Signature:", tx);
  } catch (err) {
    console.error("Error initializing game:", err);
    throw err;
  }

  // Mint some tokens to the user for testing
  console.log("\n=== Minting Test Tokens ===");

  const userTokenAccount = await getAssociatedTokenAddress(
    gambaMint.publicKey,
    provider.wallet.publicKey
  );

  // Create user's token account
  try {
    const createAtaIx = createAssociatedTokenAccountInstruction(
      provider.wallet.publicKey,
      userTokenAccount,
      provider.wallet.publicKey,
      gambaMint.publicKey
    );

    const tx = new anchor.web3.Transaction().add(createAtaIx);
    await provider.sendAndConfirm(tx);
    console.log("✅ User token account created:", userTokenAccount.toString());
  } catch (err) {
    console.log("Token account may already exist");
  }

  // Mint 1000 tokens
  try {
    const amount = new BN(1000 * 10 ** 9); // 1000 tokens with 9 decimals
    const tx = await program.methods
      .mintGambaTokens(amount)
      .accounts({
        gambaMint: gambaMint.publicKey,
        userTokenAccount: userTokenAccount,
        gameAuthority: gameAuthority,
        tokenProgram: TOKEN_PROGRAM_ID,
      })
      .rpc();

    console.log("✅ Minted 1000 GAMBA tokens! Signature:", tx);
  } catch (err) {
    console.error("Error minting tokens:", err);
    throw err;
  }

  // Mint tokens to the game vault for payouts
  console.log("\n=== Funding Game Vault ===");
  try {
    const vaultAmount = new BN(10000 * 10 ** 9); // 10000 tokens
    const tx = await program.methods
      .mintGambaTokens(vaultAmount)
      .accounts({
        gambaMint: gambaMint.publicKey,
        userTokenAccount: gameVault,
        gameAuthority: gameAuthority,
        tokenProgram: TOKEN_PROGRAM_ID,
      })
      .rpc();

    console.log("✅ Funded game vault with 10000 GAMBA tokens! Signature:", tx);
  } catch (err) {
    console.error("Error funding vault:", err);
    throw err;
  }

  console.log("\n=== Setup Complete! ===");
  console.log("Program ID:", program.programId.toString());
  console.log("Gamba Mint:", gambaMint.publicKey.toString());
  console.log("Game State:", gameState.toString());
  console.log("Game Vault:", gameVault.toString());
  console.log("User Token Account:", userTokenAccount.toString());

  console.log("\n📝 Save these addresses for your frontend!");
}

main().then(
  () => process.exit(0),
  (err) => {
    console.error(err);
    process.exit(1);
  }
);

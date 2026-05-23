# SEP-41 Token Contract

This is a SEP-41 compliant token contract built on the Stellar blockchain using the Soroban SDK. SEP-41 is Stellar's token standard, similar to ERC-20 on Ethereum, that defines a common interface for fungible tokens. The contract implements all standard token operations including transfers, allowances, burning, and minting, with automatic minting of the initial supply upon deployment.

## What It Does

The contract handles all the basic token operations like :
- Check how many tokens someone has
- Transfer tokens between addresses
- Let other addresses spend your tokens 
- Burn tokens to reduce the total supply
- Mint new tokens, and this happens automatically when you deploy
- Pause/resume all transfers (admin only)
- Enforce maximum supply limit to prevent over-minting

## Building the Contract

Make sure  the Stellar CLI is installed then run the folllowing command in the terminal:

```bash
stellar contract build
```

This creates a WASM file ready for deployment

## Running Tests

To test if everything works run the following:

```bash
cd contracts/sep41-token
cargo test
```

The tests will cover transferring tokens, burning, allowances, and all the other functions

## Deploying to Testnet

To deploy to the Stellar testnet, you need to configure your Stellar CLI with your identity first, you can do this by running the commands:

```bash
stellar keys generate <identity_name> --network testnet
stellar keys use <identity_name>
stellar keys fund <identity_name> --network testnet
```

Then deploy the contract to stellar usig the command:

```bash
stellar contract deploy --wasm target/wasm32v1-none/release/sep41_token.wasm --network testnet
```

**Deployed Contract**
The contract I deployed for this was: `CCNGVQLZHXH2GQTPJNSPHYVNURLK65AWFBEXI5DQ54HI55QKWGL6IWB7`

## Project Structure

```
contracts/sep41-token/
├── src/
│   ├── lib.rs          # Module setup
│   ├── our_token.rs    # Main contract code
│   ├── token_trait.rs  # SEP-41 trait definition
│   ├── storage.rs      # Storage keys
│   ├── events.rs       # Event structures
│   ├── error.rs        # Error types
│   └── test.rs         # Tests
└── Cargo.toml
```


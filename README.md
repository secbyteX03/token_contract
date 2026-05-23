# SEP-41 Token Contract

This is a token contract I built on Stellar using Soroban. It follows the SEP-41 standard, which is basically Stellar's version of ERC-20 tokens.

## What It Does

The contract handles all the basic token operations like :
- Check how many tokens someone has
- Transfer tokens between addresses
- Let other addresses spend your tokens 
- Burn tokens to reduce the total supply
- Mint new tokens, and this happens automatically when you deploy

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
The contract I deployed for this was: `CABPCRXGAUJQECTLIBJOBEYSW4W2LEA2EJ4VQHER4D2STNAX72BLUVXO`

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


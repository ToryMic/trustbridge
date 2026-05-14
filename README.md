# TrustBridge

Decentralized Identity & Credential Verification Layer for Stellar dApps.

This repository contains the Phase 1 core MVP for TrustBridge, a Soroban smart contract acting as an on-chain credential registry.

## Setup Instructions

### Prerequisites
1. [Rust](https://rustup.rs/) installed.
2. Target `wasm32-unknown-unknown` added:
   ```bash
   rustup target add wasm32-unknown-unknown
   ```
3. Soroban CLI installed:
   ```bash
   cargo install --locked soroban-cli
   ```

### Building
To compile the contract to WebAssembly:
```bash
cargo build --target wasm32-unknown-unknown --release
```
The output will be found in `target/wasm32-unknown-unknown/release/trustbridge.wasm`.

### Testing
Run the built-in unit tests using `cargo test`:
```bash
cargo test
```

### Environment Variables for Deployment
If using `soroban-cli` to deploy to a testnet or mainnet, you should configure your network and identity.
Do not hardcode secrets or private keys anywhere in this project. Use the CLI `config` commands or environment variables:
```bash
export SOROBAN_NETWORK=testnet
export SOROBAN_ACCOUNT=default
```

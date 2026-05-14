# Architecture Document
## TrustBridge — Decentralized Identity & Credential Verification Layer

### System Design
TrustBridge acts as an on-chain middleware registry on the Stellar network. It consists of a Soroban smart contract `TrustBridgeRegistry`.
- `Issuer`: Trusted accounts that can write credentials.
- `Subject`: Stellar addresses receiving the credentials.
- `Consumer`: Other Soroban contracts or frontends querying the registry.

### Tech Stack Choices
- **Language:** Rust. Chosen because it is the standard, safest, and most performant language for compiling to WebAssembly (Wasm) for Soroban smart contracts.
- **Environment:** Stellar Soroban CLI for testing and deployment.
- **Testing:** Rust built-in tests (`cargo test`) to simulate the Soroban environment efficiently without requiring a live node.
- **Access Control:** Custom lightweight RBAC for Phase 1 (expandable to OpenZeppelin in Phase 2).

### Data Flow
1. **Issuance:** Issuer authenticates via Stellar transaction signature -> Invokes `issue_credential(subject, credential_type, expiration)` -> Contract stores the mapping `(subject, credential_type) => Valid`.
2. **Verification:** Consumer contract invokes `verify_credential(subject, credential_type)` -> Contract reads storage -> Returns `bool`.
3. **Revocation:** Issuer invokes `revoke_credential(subject, credential_type)` -> Contract updates storage mapping to `Invalid` or removes the entry.

### Security Model
- **Authentication:** All state-changing operations require `env.auth(issuer_address)` to ensure only the authorized key can mutate state.
- **Authorization:** Only the contract admin can add or remove Issuers (in later phases).
- **Data Privacy:** No PII is stored on-chain. `credential_type` is an opaque identifier (e.g., a hash or predefined `Symbol`). The actual PII remains off-chain with the issuer.
- **Input Validation:** Proper bounds checking and verification of expiration timestamps are required before any credential verification returns `true`.
- **Dependencies:** Pinned versions in `Cargo.toml`. No unpinned wildcards.

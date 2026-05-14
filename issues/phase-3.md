Title: Phase 3 — Frontend Integration SDK

Body:
### Scope
With the on-chain Soroban contract supporting multi-issuer access, we need to make it easy for frontend developers to integrate TrustBridge. Phase 3 focuses on creating a TypeScript SDK and a demonstration frontend that connects to Freighters and queries credential status.

### User Stories
- As a dApp developer, I want to install `@trustbridge/sdk` via npm and check a user's KYC status in two lines of code.
- As an end-user, I want to see what credentials I currently hold in a friendly UI dashboard.

### Technical Tasks
- Initialize a `pnpm` workspace with a `packages/sdk` and `apps/demo`.
- Create TypeScript bindings using the `soroban-cli bindings` command against the deployed Phase 2 contract.
- Create a simple React hook `useCredential(address, credentialId)` to encapsulate the RPC calls.
- Build a Demo dashboard UI to demonstrate querying a user's wallet address.

### Dependencies on Prior Phases
- Depends on Phase 1 and Phase 2.
- Requires the Soroban contract to be deployed to testnet so the demo app has a target.

### Known Risks
- The `soroban-client` SDK and TS bindings are frequently updated; we need to pin exact versions of Stellar dependencies.

Labels: phase-3, enhancement

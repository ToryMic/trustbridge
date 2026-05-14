Title: Phase 2 — Decentralized Issuers & Multi-Sig Access Control

Body:
### Scope
Currently, the MVP (Phase 1) only supports a single admin/issuer mapping. Phase 2 expands the TrustBridge registry to support a whitelisted array of verified Issuers and utilizes OpenZeppelin-like Role-Based Access Control (RBAC) to allow DAOs or multi-sig wallets to govern who can issue credentials.

### User Stories
- As a registry administrator, I need to add and remove multiple Issuers to scale credential issuance.
- As an issuer, I need my credentials mapped correctly so consumers know *who* attested to the data.
- As a DAO, I want to use a multi-sig approach to upgrade the registry or rotate the admin keys.

### Technical Tasks
- Upgrade the Soroban smart contract to manage a map of `(Address => Role)`.
- Implement `grant_role` and `revoke_role` functionality.
- Modify `issue_credential` and `revoke_credential` to require the `Issuer` role instead of checking a single admin.
- Write unit tests for multiple issuers and permission denial scenarios.

### Dependencies on Prior Phases
- Depends on the successful completion and deployment of Phase 1 (Core MVP).

### Known Risks
- Adding complex RBAC could increase the contract's Wasm size or gas costs. Careful optimization and use of standard Stellar auth will be needed.

Labels: phase-2, enhancement

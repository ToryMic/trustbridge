# Product Requirements Document (PRD)
## TrustBridge — Decentralized Identity & Credential Verification Layer

### Problem Statement
Stellar dApps (like escrow, crowdfunding, and freelance marketplaces) need to verify user identities, KYC status, and roles before interacting with them. However, there is no shared credential verification layer. While `did:stellar` registries exist (e.g., ACTA-Team), there is a lack of a consumer layer to attach and verify credentials across the ecosystem in a privacy-preserving way.

### Target Users
1. **dApp Developers:** Need a simple Soroban interface to query if a user meets specific criteria (e.g., "is KYC verified", "is accredited") without handling PII.
2. **End Users:** Want a single, reusable identity across the Stellar ecosystem where they control what credentials to reveal.
3. **Credential Issuers:** Trusted entities (KYC providers, DAOs) that issue attestations.

### Core Features (MVP / Phase 1)
- Smart contract interface (Soroban) to map Stellar addresses to specific credential hashes.
- Ability for a designated "Issuer" role to issue or revoke a credential (e.g., `is_kyc_verified`) for a Stellar address.
- Ability for any consumer contract or dApp to query the credential status of an address.

### Non-Goals
- Handling off-chain PII storage (PII stays with the issuer/user, only verifiable attestations are on-chain).
- Creating a new DID standard (we consume existing `did:stellar` or standard address mappings).
- Full ZK-proofs for arbitrary logic (sticking to simple boolean or enum claims for now).

### Success Metrics
- Phase 1 core contracts deployed to Stellar testnet/futurenet successfully.
- 100% test coverage for credential issuance, revocation, and verification.
- Documentation allows a developer to integrate the query interface in under 15 minutes.

### Phase Boundaries
- **Phase 1 (MVP Core):** Basic on-chain credential registry. One issuer, multiple users. Simple boolean queries (e.g., `has_credential(user, credential_id)`). Setup project structure, basic Soroban contract, and local tests.
- **Phase 2 (Decentralized Issuers & Multi-Sig):** Multiple whitelisted issuers, role-based access control using OpenZeppelin Stellar contracts, multi-sig revocation.
- **Phase 3 (Frontend Integration SDK):** TypeScript SDK for dApp frontends to easily query and present credential status. Integration with a `did:stellar` resolver.
- **Phase 4 (Advanced Privacy & ZK):** Integration with off-chain zero-knowledge proofs to allow users to prove credentials without revealing the issuer or timestamp.

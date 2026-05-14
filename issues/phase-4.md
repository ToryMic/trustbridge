Title: Phase 4 — Advanced Privacy & Zero-Knowledge Integration

Body:
### Scope
Storing simple booleans on-chain is sufficient for MVP, but to maximize user privacy, TrustBridge should support off-chain Zero-Knowledge (ZK) proofs. Phase 4 will allow users to generate a ZK proof of an attestation (e.g., "I am over 18" or "I am from a non-sanctioned country") without revealing their exact data or timestamp to the on-chain registry.

### User Stories
- As a privacy-conscious user, I want to prove I meet a dApp's requirements without exposing exactly who verified me or when.
- As a developer, I want to seamlessly accept ZK-proofs as a credential type in the TrustBridge registry.

### Technical Tasks
- Research ZK frameworks compatible with Stellar/Soroban (e.g., Circom, Noir).
- Implement a proof verification function inside the Soroban contract.
- Update the TS SDK to help frontends generate and submit the proof alongside the credential query.

### Dependencies on Prior Phases
- Depends on Phase 3 for the established frontend and SDK ecosystem.
- May require migration or an upgraded smart contract deployment.

### Known Risks
- ZK proof verification on-chain is computationally expensive and might hit Soroban gas/instruction limits.
- Requires deep cryptographic expertise to ensure no data leakage.

Labels: phase-4, enhancement

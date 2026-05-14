#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Env, Address, Symbol};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DataKey {
    Admin,
    Credential(Address, Symbol),
}

#[contract]
pub struct TrustBridgeRegistry;

#[contractimpl]
impl TrustBridgeRegistry {
    pub fn initialize(env: Env, admin: Address) {
        if env.storage().instance().has(&DataKey::Admin) {
            panic!("Already initialized");
        }
        env.storage().instance().set(&DataKey::Admin, &admin);
    }

    pub fn issue_credential(env: Env, subject: Address, credential_type: Symbol) {
        let admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        admin.require_auth();

        let key = DataKey::Credential(subject, credential_type);
        env.storage().persistent().set(&key, &true);
    }

    pub fn revoke_credential(env: Env, subject: Address, credential_type: Symbol) {
        let admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        admin.require_auth();

        let key = DataKey::Credential(subject, credential_type);
        env.storage().persistent().set(&key, &false);
    }

    pub fn verify_credential(env: Env, subject: Address, credential_type: Symbol) -> bool {
        let key = DataKey::Credential(subject, credential_type);
        env.storage().persistent().get(&key).unwrap_or(false)
    }
}

mod test;

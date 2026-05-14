#![cfg(test)]
use super::*;
use soroban_sdk::{symbol_short, Env, Address, testutils::Address as _};

#[test]
fn test_issue_and_verify() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register_contract(None, TrustBridgeRegistry);
    let client = TrustBridgeRegistryClient::new(&env, &contract_id);

    let admin = Address::generate(&env);
    let subject = Address::generate(&env);
    let cred_type = symbol_short!("kyc");

    client.initialize(&admin);
    assert_eq!(client.verify_credential(&subject, &cred_type), false);

    client.issue_credential(&subject, &cred_type);
    assert_eq!(client.verify_credential(&subject, &cred_type), true);
}

#[test]
fn test_revoke() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register_contract(None, TrustBridgeRegistry);
    let client = TrustBridgeRegistryClient::new(&env, &contract_id);

    let admin = Address::generate(&env);
    let subject = Address::generate(&env);
    let cred_type = symbol_short!("kyc");

    client.initialize(&admin);
    client.issue_credential(&subject, &cred_type);
    assert_eq!(client.verify_credential(&subject, &cred_type), true);

    client.revoke_credential(&subject, &cred_type);
    assert_eq!(client.verify_credential(&subject, &cred_type), false);
}

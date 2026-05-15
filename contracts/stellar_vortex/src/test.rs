#![cfg(test)]
use soroban_sdk::{testutils::Address as _, Address, Env};
use crate::{StellarVortex, StellarVortexClient};

#[test]
fn test_initialize() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register_contract(None, StellarVortex);
    let client = StellarVortexClient::new(&env, &contract_id);

    let admin = Address::generate(&env);
    let token = Address::generate(&env);
    client.initialize(&admin, &token);

    assert_eq!(client.pool_size(), 0);
}

#[test]
#[should_panic(expected = "already initialised")]
fn test_double_initialize_panics() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register_contract(None, StellarVortex);
    let client = StellarVortexClient::new(&env, &contract_id);

    let admin = Address::generate(&env);
    let token = Address::generate(&env);
    client.initialize(&admin, &token);
    client.initialize(&admin, &token); // should panic
}

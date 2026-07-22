#![cfg(test)]

// Test suite for PayLock Escrow.
//
// Exactly 5 tests, as required:
//   1. Happy path       — full fund -> deliver -> release flow succeeds
//   2. Edge case         — unauthorized caller cannot release payment
//   3. State verification — storage correctly reflects Funded state after fund_escrow
//   4. Project-specific edge case — cannot mark delivered before funding
//   5. Project-specific failure  — cannot fund the same escrow twice

use super::*;
use soroban_sdk::testutils::Address as _;
use soroban_sdk::{token, Env};

/// Helper: deploys a Stellar Asset Contract (SAC) test token and returns
/// (token address, token admin client) so tests can mint and check balances.
fn create_token_contract<'a>(
    env: &Env,
    admin: &Address,
) -> (Address, token::StellarAssetClient<'a>) {
    let contract_address = env.register_stellar_asset_contract_v2(admin.clone());
    let admin_client = token::StellarAssetClient::new(env, &contract_address.address());
    (contract_address.address(), admin_client)
}

#[test]
fn test_happy_path_full_escrow_flow() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register_contract(None, PaylockEscrowContract);
    let client = PaylockEscrowContractClient::new(&env, &contract_id);

    let client_addr = Address::generate(&env);
    let freelancer_addr = Address::generate(&env);
    let token_admin = Address::generate(&env);

    let (token_addr, token_admin_client) = create_token_contract(&env, &token_admin);
    token_admin_client.mint(&client_addr, &1000);

    // 1. Client funds escrow
    client.fund_escrow(&client_addr, &freelancer_addr, &token_addr, &500);

    // 2. Freelancer marks delivered
    client.mark_delivered(&freelancer_addr);

    // 3. Client releases payment
    client.release_payment(&client_addr);

    let token_client = token::Client::new(&env, &token_addr);
    assert_eq!(token_client.balance(&freelancer_addr), 500);
    assert_eq!(token_client.balance(&client_addr), 500);

    let escrow = client.get_escrow();
    assert_eq!(escrow.status, EscrowStatus::Released);
}

#[test]
fn test_unauthorized_caller_cannot_release() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register_contract(None, PaylockEscrowContract);
    let client = PaylockEscrowContractClient::new(&env, &contract_id);

    let client_addr = Address::generate(&env);
    let freelancer_addr = Address::generate(&env);
    let random_addr = Address::generate(&env);
    let token_admin = Address::generate(&env);

    let (token_addr, token_admin_client) = create_token_contract(&env, &token_admin);
    token_admin_client.mint(&client_addr, &1000);

    client.fund_escrow(&client_addr, &freelancer_addr, &token_addr, &500);
    client.mark_delivered(&freelancer_addr);

    // A random address (not the client) attempting release should fail the
    // contract's own state check, since escrow.client != random_addr.
    let result = client.try_release_payment(&random_addr);
    assert!(result.is_err());
}

#[test]
fn test_state_reflects_funded_after_fund_escrow() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register_contract(None, PaylockEscrowContract);
    let client = PaylockEscrowContractClient::new(&env, &contract_id);

    let client_addr = Address::generate(&env);
    let freelancer_addr = Address::generate(&env);
    let token_admin = Address::generate(&env);

    let (token_addr, token_admin_client) = create_token_contract(&env, &token_admin);
    token_admin_client.mint(&client_addr, &1000);

    client.fund_escrow(&client_addr, &freelancer_addr, &token_addr, &300);

    let escrow = client.get_escrow();
    assert_eq!(escrow.status, EscrowStatus::Funded);
    assert_eq!(escrow.amount, 300);
    assert_eq!(escrow.client, client_addr);
    assert_eq!(escrow.freelancer, freelancer_addr);
}

#[test]
fn test_cannot_mark_delivered_before_funding() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register_contract(None, PaylockEscrowContract);
    let client = PaylockEscrowContractClient::new(&env, &contract_id);

    let freelancer_addr = Address::generate(&env);

    // No fund_escrow call has happened yet, so this must fail with NotFound.
    let result = client.try_mark_delivered(&freelancer_addr);
    assert!(result.is_err());
}

#[test]
fn test_cannot_fund_same_escrow_twice() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register_contract(None, PaylockEscrowContract);
    let client = PaylockEscrowContractClient::new(&env, &contract_id);

    let client_addr = Address::generate(&env);
    let freelancer_addr = Address::generate(&env);
    let token_admin = Address::generate(&env);

    let (token_addr, token_admin_client) = create_token_contract(&env, &token_admin);
    token_admin_client.mint(&client_addr, &1000);

    client.fund_escrow(&client_addr, &freelancer_addr, &token_addr, &400);

    // Second fund attempt on the same contract instance must fail.
    let result = client.try_fund_escrow(&client_addr, &freelancer_addr, &token_addr, &100);
    assert!(result.is_err());
}

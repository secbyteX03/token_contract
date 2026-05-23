#![cfg(test)]

use soroban_sdk::{testutils::Address as _, Address, Env, MuxedAccount, String};

use crate::our_token::{SibToken, SibTokenClient};

struct SetUpResult<'a> {
    env: Env,
    client: SibTokenClient<'a>,
    admin: Address,
    sender: Address,
    receiver: Address,
}

fn setup<'a>() -> SetUpResult<'a> {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register(SibToken, ());

    let client = SibTokenClient::new(&env, &contract_id);

    let admin = Address::generate(&env);
    let sender = Address::generate(&env);
    let receiver = Address::generate(&env);

    // Initialize contract with mint and max supply
    client.__init(&admin, &1_000_000, &10_000_000);

    SetUpResult {
        env,
        client,
        admin,
        sender,
        receiver,
    }
}

#[test]
fn test_name() {
    let setup_result = setup();

    let name = setup_result.client.name();
    let token_name = String::from_str(&setup_result.env, "SibToken");
    assert_eq!(name, token_name);
}

#[test]
fn test_symbol() {
    let setup_result = setup();

    let name = setup_result.client.symbol();
    let token_name = String::from_str(&setup_result.env, "SIB");

    let not_token_name = String::from_str(&setup_result.env, "Sib");
    assert_eq!(name, token_name);
    assert_ne!(name, not_token_name);
}

#[test]
fn test_decimal() {
    let setup_result = setup();

    let decimal = setup_result.client.decimals();
    let token_decimal = 18;

    assert_eq!(decimal, token_decimal);
}

#[test]
fn test_balance() {
    let setup_result = setup();

    let balance = setup_result.client.balance(&setup_result.admin);
    assert_eq!(balance, 1_000_000);
}

#[test]
fn test_mint() {
    let setup_result = setup();

    let initial_balance = setup_result.client.balance(&setup_result.admin);
    assert_eq!(initial_balance, 1_000_000);

    // Mint additional tokens to sender
    setup_result.client.mint(&setup_result.sender, &500_000);

    let sender_balance = setup_result.client.balance(&setup_result.sender);
    assert_eq!(sender_balance, 500_000);
}

#[test]
fn test_transfer() {
    let setup_result = setup();

    // Transfer from admin to sender
    let to_muxed = MuxedAccount::from_address(&setup_result.sender);
    setup_result.client.transfer(&setup_result.admin, &to_muxed, &100_000);

    let admin_balance = setup_result.client.balance(&setup_result.admin);
    let sender_balance = setup_result.client.balance(&setup_result.sender);

    assert_eq!(admin_balance, 900_000);
    assert_eq!(sender_balance, 100_000);
}

#[test]
fn test_approve() {
    let setup_result = setup();

    // Admin approves sender to spend 50000
    setup_result.client.approve(&setup_result.admin, &setup_result.sender, &50000, &100);

    let allowance = setup_result.client.allowance(&setup_result.admin, &setup_result.sender);
    assert_eq!(allowance, 50000);
}

#[test]
fn test_transfer_from() {
    let setup_result = setup();

    // Admin approves sender to spend 100000
    setup_result.client.approve(&setup_result.admin, &setup_result.sender, &100_000, &100);

    // Sender transfers 50000 from admin to receiver
    setup_result.client.transfer_from(&setup_result.sender, &setup_result.admin, &setup_result.receiver, &50000);

    let admin_balance = setup_result.client.balance(&setup_result.admin);
    let receiver_balance = setup_result.client.balance(&setup_result.receiver);
    let allowance = setup_result.client.allowance(&setup_result.admin, &setup_result.sender);

    assert_eq!(admin_balance, 950_000);
    assert_eq!(receiver_balance, 50_000);
    assert_eq!(allowance, 50_000);
}

#[test]
fn test_burn() {
    let setup_result = setup();

    // Burn 100000 from admin
    setup_result.client.burn(&setup_result.admin, &100_000);

    let admin_balance = setup_result.client.balance(&setup_result.admin);
    assert_eq!(admin_balance, 900_000);
}

#[test]
fn test_burn_from() {
    let setup_result = setup();

    // Admin approves sender to burn 100000
    setup_result.client.approve(&setup_result.admin, &setup_result.sender, &100_000, &100);

    // Sender burns 50000 from admin
    setup_result.client.burn_from(&setup_result.sender, &setup_result.admin, &50_000);

    let admin_balance = setup_result.client.balance(&setup_result.admin);
    let allowance = setup_result.client.allowance(&setup_result.admin, &setup_result.sender);

    assert_eq!(admin_balance, 950_000);
    assert_eq!(allowance, 50_000);
}

#[test]
fn test_pause_unpause() {
    let setup_result = setup();

    // Contract should not be paused initially
    assert_eq!(setup_result.client.is_paused(), false);

    // Pause the contract
    setup_result.client.pause(&setup_result.admin);
    assert_eq!(setup_result.client.is_paused(), true);

    // Unpause the contract
    setup_result.client.unpause(&setup_result.admin);
    assert_eq!(setup_result.client.is_paused(), false);
}

#[test]
fn test_pause_prevents_transfer() {
    let setup_result = setup();

    // Pause the contract
    setup_result.client.pause(&setup_result.admin);

    // Transfer should fail when paused
    let to_muxed = MuxedAccount::from_address(&setup_result.sender);
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        setup_result.client.transfer(&setup_result.admin, &to_muxed, &100_000);
    }));
    assert!(result.is_err());
}

#[test]
fn test_max_supply() {
    let setup_result = setup();

    assert_eq!(setup_result.client.get_max_supply(), 10_000_000);
    assert_eq!(setup_result.client.get_total_supply(), 1_000_000);

    // Minting beyond max supply should fail
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        setup_result.client.mint(&setup_result.sender, &10_000_000);
    }));
    assert!(result.is_err());
}

#[test]
fn test_total_supply_tracking() {
    let setup_result = setup();

    assert_eq!(setup_result.client.get_total_supply(), 1_000_000);

    // Mint more tokens
    setup_result.client.mint(&setup_result.sender, &500_000);
    assert_eq!(setup_result.client.get_total_supply(), 1_500_000);

    // Burn tokens
    setup_result.client.burn(&setup_result.admin, &100_000);
    assert_eq!(setup_result.client.get_total_supply(), 1_400_000);
}

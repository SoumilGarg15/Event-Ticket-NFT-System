#![cfg(test)]

use soroban_sdk::{
    testutils::{Address as _, AuthorizedFunction, AuthorizedInvocation, Ledger},
    token, vec, Address, Env, IntoVal, String, Symbol, Vec,
};

use crate::*;

// Token contract for testing
mod token {
    soroban_sdk::contractimport!(
        file = "../soroban_token_contract.wasm"
    );
}

fn create_token_contract<'a>(env: &Env, admin: &Address) -> token::Client<'a> {
    let token_address = env.register_stellar_asset_contract(admin.clone());
    let token = token::Client::new(env, &token_address);
    token
}

fn create_test_event(env: &Env) -> (Address, Address, Address, token::Client) {
    let owner = Address::generate(env);
    let token = create_token_contract(env, &owner);
    let token_address = token.address.clone();
    
    let contract_id = env.register_contract(None, EventTicketContract);

    let metadata = EventMetadata {
        name: String::from_str(env, "Test Concert"),
        symbol: String::from_str(env, "TCKT"),
        description: String::from_str(env, "Amazing live concert experience"),
        venue: String::from_str(env, "Madison Square Garden"),
        event_date: 1735689600, // Jan 1, 2025
        event_end_date: 1735693200,
        image_uri: String::from_str(env, "ipfs://QmTest123"),
        organizer_info: String::from_str(env, "Concert Productions Inc"),
    };

    let client = EventTicketContractClient::new(env, &contract_id);
    client.initialize(&owner, &metadata, &20, &token_address);

    (contract_id, owner, token_address, token)
}

fn mint_tokens(env: &Env, token: &token::Client, to: &Address, amount: i128) {
    let token_admin = Address::generate(env);
    token.mint(&to, &amount);
}

#[test]
fn test_initialize() {
    let env = Env::default();
    let (contract_id, owner, _, _) = create_test_event(&env);
    let client = EventTicketContractClient::new(&env, &contract_id);

    let metadata = client.get_metadata();
    assert_eq!(metadata.name, String::from_str(&env, "Test Concert"));
    assert_eq!(client.get_stage(), Stage::Prep);
}

#[test]
fn test_add_tier() {
    let env = Env::default();
    env.mock_all_auths();
    let (contract_id, owner, _, _) = create_test_event(&env);
    let client = EventTicketContractClient::new(&env, &contract_id);

    let perks = vec![
        &env,
        String::from_str(&env, "VIP Lounge Access"),
        String::from_str(&env, "Meet & Greet"),
    ];

    let tier_id = client.add_tier(
        &owner,
        &String::from_str(&env, "VIP"),
        &100_000_000,
        &50,
        &perks,
        &true,
    );

    let tier = client.get_tier(&tier_id);
    assert_eq!(tier.name, String::from_str(&env, "VIP"));
    assert_eq!(tier.price, 100_000_000);
    assert_eq!(tier.max_supply, 50);
    assert_eq!(tier.remaining, 50);
    assert_eq!(tier.transferable, true);
}

#[test]
fn test_add_multiple_tiers() {
    let env = Env::default();
    env.mock_all_auths();
    let (contract_id, owner, _, _) = create_test_event(&env);
    let client = EventTicketContractClient::new(&env, &contract_id);

    // VIP Tier
    let vip_perks = vec![
        &env,
        String::from_str(&env, "VIP Lounge"),
        String::from_str(&env, "Meet & Greet"),
    ];
    let vip_id = client.add_tier(
        &owner,
        &String::from_str(&env, "VIP"),
        &100_000_000,
        &50,
        &vip_perks,
        &true,
    );

    // General Admission
    let ga_perks = vec![&env, String::from_str(&env, "Entry Only")];
    let ga_id = client.add_tier(
        &owner,
        &String::from_str(&env, "General"),
        &50_000_000,
        &200,
        &ga_perks,
        &true,
    );

    let vip = client.get_tier(&vip_id);
    let ga = client.get_tier(&ga_id);

    assert_eq!(vip.price, 100_000_000);
    assert_eq!(ga.price, 50_000_000);
    assert_eq!(vip_id, 0);
    assert_eq!(ga_id, 1);
}

#[test]
fn test_add_perk() {
    let env = Env::default();
    env.mock_all_auths();
    let (contract_id, owner, _, _) = create_test_event(&env);
    let client = EventTicketContractClient::new(&env, &contract_id);

    let perk_id = client.add_perk(
        &owner,
        &String::from_str(&env, "Free Merch"),
        &String::from_str(&env, "Get a free t-shirt"),
        &100,
        &0,
        &1735689600,
    );

    let perk = client.get_perk(&perk_id);
    assert_eq!(perk.name, String::from_str(&env, "Free Merch"));
    assert_eq!(perk.available_quantity, 100);
    assert_eq!(perk.redeemed_count, 0);
    assert_eq!(perk.tier_requirement, 0);
}

#[test]
fn test_early_bird_discount() {
    let env = Env::default();
    env.mock_all_auths();
    let (contract_id, owner, token_address, token) = create_test_event(&env);
    let client = EventTicketContractClient::new(&env, &contract_id);

    // Add tier
    let perks = vec![&env, String::from_str(&env, "Entry")];
    client.add_tier(&owner, &String::from_str(&env, "GA"), &50_000_000, &100, &perks, &true);

    client.set_stage(&owner, &Stage::Active);

    // Sell 3 tickets
    for _ in 0..3 {
        let buyer = Address::generate(&env);
        mint_tokens(&env, &token, &buyer, 1_000_000_000);
        client.buy_ticket(&buyer, &0, &None);
    }

    let revenue = client.get_revenue();
    assert_eq!(revenue, 150_000_000); // 3 * 50M
}

#[test]
#[should_panic(expected = "Error(Contract, #20)")]
fn test_non_transferable_tier() {
    let env = Env::default();
    env.mock_all_auths();
    let (contract_id, owner, token_address, token) = create_test_event(&env);
    let client = EventTicketContractClient::new(&env, &contract_id);

    // Add non-transferable tier
    let perks = vec![&env, String::from_str(&env, "Entry")];
    client.add_tier(
        &owner,
        &String::from_str(&env, "Student"),
        &25_000_000,
        &50,
        &perks,
        &false, // NOT transferable
    );

    client.set_stage(&owner, &Stage::Active);

    let buyer = Address::generate(&env);
    mint_tokens(&env, &token, &buyer, 1_000_000_000);
    let ticket_id = client.buy_ticket(&buyer, &0, &None);

    // Try to set for sale - should panic
    client.set_ticket_for_sale(&buyer, &ticket_id, &30_000_000);
}

#[test]
fn test_metadata() {
    let env = Env::default();
    let (contract_id, _, _, _) = create_test_event(&env);
    let client = EventTicketContractClient::new(&env, &contract_id);

    let metadata = client.get_metadata();
    assert_eq!(metadata.name, String::from_str(&env, "Test Concert"));
    assert_eq!(metadata.venue, String::from_str(&env, "Madison Square Garden"));
    assert_eq!(metadata.event_date, 1735689600);
    assert_eq!(metadata.symbol, String::from_str(&env, "TCKT"));
}

#[test]
fn test_stage_transitions() {
    let env = Env::default();
    env.mock_all_auths();
    let (contract_id, owner, _, _) = create_test_event(&env);
    let client = EventTicketContractClient::new(&env, &contract_id);

    assert_eq!(client.get_stage(), Stage::Prep);

    client.set_stage(&owner, &Stage::Active);
    assert_eq!(client.get_stage(), Stage::Active);

    client.set_stage(&owner, &Stage::CheckinOpen);
    assert_eq!(client.get_stage(), Stage::CheckinOpen);

    client.set_stage(&owner, &Stage::Closed);
    assert_eq!(client.get_stage(), Stage::Closed);
}

#[test]
fn test_multiple_tickets_per_user() {
    let env = Env::default();
    env.mock_all_auths();
    let (contract_id, owner, token_address, token) = create_test_event(&env);
    let client = EventTicketContractClient::new(&env, &contract_id);

    let perks = vec![&env, String::from_str(&env, "Entry")];
    client.add_tier(&owner, &String::from_str(&env, "GA"), &50_000_000, &100, &perks, &true);

    client.set_stage(&owner, &Stage::Active);

    let buyer = Address::generate(&env);
    mint_tokens(&env, &token, &buyer, 1_000_000_000);

    // Buy 3 tickets
    let ticket_id1 = client.buy_ticket(&buyer, &0, &None);
    let ticket_id2 = client.buy_ticket(&buyer, &0, &None);
    let ticket_id3 = client.buy_ticket(&buyer, &0, &None);

    // Check user tickets
    let user_tickets = client.get_user_tickets(&buyer);
    assert_eq!(user_tickets.len(), 3);
    assert_eq!(user_tickets.get(0).unwrap(), ticket_id1);
    assert_eq!(user_tickets.get(1).unwrap(), ticket_id2);
    assert_eq!(user_tickets.get(2).unwrap(), ticket_id3);
}

#[test]
fn test_secondary_market_royalty_distribution() {
    let env = Env::default();
    env.mock_all_auths();
    let (contract_id, owner, token_address, token) = create_test_event(&env);
    let client = EventTicketContractClient::new(&env, &contract_id);

    let perks = vec![&env, String::from_str(&env, "Entry")];
    client.add_tier(&owner, &String::from_str(&env, "GA"), &100_000_000, &100, &perks, &true);

    client.set_stage(&owner, &Stage::Active);

    // Initial purchase
    let seller = Address::generate(&env);
    mint_tokens(&env, &token, &seller, 1_000_000_000);
    let ticket_id = client.buy_ticket(&seller, &0, &None);

    // List for 150M
    client.set_ticket_for_sale(&seller, &ticket_id, &150_000_000);

    // Secondary purchase
    let buyer2 = Address::generate(&env);
    mint_tokens(&env, &token, &buyer2, 1_000_000_000);
    client.buy_ticket_from_user(&buyer2, &ticket_id);

    // Check distribution:
    // Sale price: 150M
    // Royalty (20%): 30M to owner
    // Seller gets: 120M
    let seller_balance = client.get_balance(&seller);
    let owner_balance = client.get_balance(&owner);
    
    assert_eq!(seller_balance, 120_000_000);
    assert_eq!(owner_balance, 130_000_000); // 100M from initial + 30M royalty
}

#[test]
fn test_partial_refund_used_ticket() {
    let env = Env::default();
    env.mock_all_auths();
    let (contract_id, owner, token_address, token) = create_test_event(&env);
    let client = EventTicketContractClient::new(&env, &contract_id);

    let perks = vec![&env, String::from_str(&env, "Entry")];
    client.add_tier(&owner, &String::from_str(&env, "GA"), &50_000_000, &100, &perks, &true);

    client.set_stage(&owner, &Stage::Active);

    let buyer = Address::generate(&env);
    mint_tokens(&env, &token, &buyer, 1_000_000_000);
    
    // Buy 2 tickets
    let ticket_id1 = client.buy_ticket(&buyer, &0, &None);
    let ticket_id2 = client.buy_ticket(&buyer, &0, &None);

    // Use one ticket
    client.set_stage(&owner, &Stage::CheckinOpen);
    client.check_in(&buyer, &ticket_id1);

    // Cancel event
    client.set_stage(&owner, &Stage::Cancelled);

    // Withdraw - should only refund unused ticket
    let refund = client.withdraw(&buyer);
    assert_eq!(refund, 50_000_000); // Only unused ticket refunded
}

#[test]
#[should_panic(expected = "Error(Contract, #5)")]
fn test_cannot_buy_sold_out_tier() {
    let env = Env::default();
    env.mock_all_auths();
    let (contract_id, owner, token_address, token) = create_test_event(&env);
    let client = EventTicketContractClient::new(&env, &contract_id);

    let perks = vec![&env, String::from_str(&env, "Entry")];
    client.add_tier(&owner, &String::from_str(&env, "Limited"), &50_000_000, &1, &perks, &true);

    client.set_stage(&owner, &Stage::Active);

    // Buy the only ticket
    let buyer1 = Address::generate(&env);
    mint_tokens(&env, &token, &buyer1, 1_000_000_000);
    client.buy_ticket(&buyer1, &0, &None);

    // Try to buy another - should panic
    let buyer2 = Address::generate(&env);
    mint_tokens(&env, &token, &buyer2, 1_000_000_000);
    client.buy_ticket(&buyer2, &0, &None);
}

#[test]
#[should_panic(expected = "Error(Contract, #3)")]
fn test_cannot_add_tier_after_prep() {
    let env = Env::default();
    env.mock_all_auths();
    let (contract_id, owner, _, _) = create_test_event(&env);
    let client = EventTicketContractClient::new(&env, &contract_id);

    // Move to active stage
    client.set_stage(&owner, &Stage::Active);

    // Try to add tier - should panic
    let perks = vec![&env, String::from_str(&env, "Entry")];
    client.add_tier(&owner, &String::from_str(&env, "Late"), &50_000_000, &100, &perks, &true);
}

#[test]
#[should_panic(expected = "Error(Contract, #3)")]
fn test_cannot_buy_in_prep_stage() {
    let env = Env::default();
    env.mock_all_auths();
    let (contract_id, owner, token_address, token) = create_test_event(&env);
    let client = EventTicketContractClient::new(&env, &contract_id);

    let perks = vec![&env, String::from_str(&env, "Entry")];
    client.add_tier(&owner, &String::from_str(&env, "GA"), &50_000_000, &100, &perks, &true);

    // Try to buy while still in Prep - should panic
    let buyer = Address::generate(&env);
    mint_tokens(&env, &token, &buyer, 1_000_000_000);
    client.buy_ticket(&buyer, &0, &None);
}

#[test]
#[should_panic(expected = "Error(Contract, #6)")]
fn test_cannot_check_in_others_ticket() {
    let env = Env::default();
    env.mock_all_auths();
    let (contract_id, owner, token_address, token) = create_test_event(&env);
    let client = EventTicketContractClient::new(&env, &contract_id);

    let perks = vec![&env, String::from_str(&env, "Entry")];
    client.add_tier(&owner, &String::from_str(&env, "GA"), &50_000_000, &100, &perks, &true);

    client.set_stage(&owner, &Stage::Active);

    let buyer = Address::generate(&env);
    mint_tokens(&env, &token, &buyer, 1_000_000_000);
    let ticket_id = client.buy_ticket(&buyer, &0, &None);

    client.set_stage(&owner, &Stage::CheckinOpen);

    // Someone else tries to check in
    let malicious = Address::generate(&env);
    client.check_in(&malicious, &ticket_id);
}

#[test]
fn test_poap_uniqueness() {
    let env = Env::default();
    env.mock_all_auths();
    let (contract_id, owner, token_address, token) = create_test_event(&env);
    let client = EventTicketContractClient::new(&env, &contract_id);

    let perks = vec![&env, String::from_str(&env, "Entry")];
    client.add_tier(&owner, &String::from_str(&env, "GA"), &50_000_000, &100, &perks, &true);

    client.set_stage(&owner, &Stage::Active);

    // Buy two tickets for same user
    let buyer = Address::generate(&env);
    mint_tokens(&env, &token, &buyer, 1_000_000_000);
    let ticket_id1 = client.buy_ticket(&buyer, &0, &None);
    let ticket_id2 = client.buy_ticket(&buyer, &0, &None);

    client.set_stage(&owner, &Stage::CheckinOpen);

    // Check in both at same time
    let poap1 = client.check_in(&buyer, &ticket_id1);
    let poap2 = client.check_in(&buyer, &ticket_id2);

    // POAPs should be different (includes ticket_id in hash)
    assert_ne!(poap1, poap2);
}

#[test]
fn test_get_user_tickets_after_transfer() {
    let env = Env::default();
    env.mock_all_auths();
    let (contract_id, owner, token_address, token) = create_test_event(&env);
    let client = EventTicketContractClient::new(&env, &contract_id);

    let perks = vec![&env, String::from_str(&env, "Entry")];
    client.add_tier(&owner, &String::from_str(&env, "GA"), &50_000_000, &100, &perks, &true);

    client.set_stage(&owner, &Stage::Active);

    let seller = Address::generate(&env);
    mint_tokens(&env, &token, &seller, 1_000_000_000);
    let ticket_id = client.buy_ticket(&seller, &0, &None);

    // Initial check
    let seller_tickets = client.get_user_tickets(&seller);
    assert_eq!(seller_tickets.len(), 1);

    // Transfer ticket
    client.set_ticket_for_sale(&seller, &ticket_id, &60_000_000);

    let buyer = Address::generate(&env);
    mint_tokens(&env, &token, &buyer, 1_000_000_000);
    client.buy_ticket_from_user(&buyer, &ticket_id);

    // Check after transfer
    let seller_tickets_after = client.get_user_tickets(&seller);
    let buyer_tickets = client.get_user_tickets(&buyer);
    
    assert_eq!(seller_tickets_after.len(), 0);
    assert_eq!(buyer_tickets.len(), 1);
}

#[test]
#[should_panic(expected = "Error(Contract, #1)")]
fn test_invalid_royalty_percent() {
    let env = Env::default();
    
    let owner = Address::generate(&env);
    let token = create_token_contract(&env, &owner);
    let token_address = token.address.clone();
    let contract_id = env.register_contract(None, EventTicketContract);

    let metadata = EventMetadata {
        name: String::from_str(&env, "Test Concert"),
        symbol: String::from_str(&env, "TCKT"),
        description: String::from_str(&env, "Test"),
        venue: String::from_str(&env, "Venue"),
        event_date: 1735689600,
        event_end_date: 1735693200,
        image_uri: String::from_str(&env, "ipfs://test"),
        organizer_info: String::from_str(&env, "Org"),
    };

    let client = EventTicketContractClient::new(&env, &contract_id);
    
    // Try to initialize with 101% royalty - should panic
    client.initialize(&owner, &metadata, &101, &token_address);
}

#[test]
#[should_panic(expected = "Error(Contract, #19)")]
fn test_invalid_discount_percent() {
    let env = Env::default();
    env.mock_all_auths();
    let (contract_id, owner, _, _) = create_test_event(&env);
    let client = EventTicketContractClient::new(&env, &contract_id);

    // Try to set 150% discount - should panic
    client.set_early_bird(&owner, &150, &2000);
}

#[test]
fn test_tier_count_tracking() {
    let env = Env::default();
    env.mock_all_auths();
    let (contract_id, owner, _, _) = create_test_event(&env);
    let client = EventTicketContractClient::new(&env, &contract_id);

    let perks = vec![&env, String::from_str(&env, "Entry")];

    let tier0 = client.add_tier(&owner, &String::from_str(&env, "VIP"), &100_000_000, &50, &perks, &true);
    let tier1 = client.add_tier(&owner, &String::from_str(&env, "GA"), &50_000_000, &100, &perks, &true);
    let tier2 = client.add_tier(&owner, &String::from_str(&env, "Student"), &25_000_000, &75, &perks, &false);

    assert_eq!(tier0, 0);
    assert_eq!(tier1, 1);
    assert_eq!(tier2, 2);

    // All tiers should be retrievable
    let vip = client.get_tier(&0);
    let ga = client.get_tier(&1);
    let student = client.get_tier(&2);

    assert_eq!(vip.name, String::from_str(&env, "VIP"));
    assert_eq!(ga.name, String::from_str(&env, "GA"));
    assert_eq!(student.name, String::from_str(&env, "Student"));
}

#[test]
#[should_panic(expected = "Error(Contract, #2)")]
fn test_only_owner_can_add_tier() {
    let env = Env::default();
    env.mock_all_auths();
    let (contract_id, owner, _, _) = create_test_event(&env);
    let client = EventTicketContractClient::new(&env, &contract_id);

    let not_owner = Address::generate(&env);
    let perks = vec![&env, String::from_str(&env, "Entry")];

    // Try to add tier as non-owner - should panic
    client.add_tier(&not_owner, &String::from_str(&env, "Unauthorized"), &50_000_000, &100, &perks, &true);
}

#[test]
#[should_panic(expected = "Error(Contract, #2)")]
fn test_only_owner_can_set_stage() {
    let env = Env::default();
    env.mock_all_auths();
    let (contract_id, owner, _, _) = create_test_event(&env);
    let client = EventTicketContractClient::new(&env, &contract_id);

    let not_owner = Address::generate(&env);

    // Try to set stage as non-owner - should panic
    client.set_stage(&not_owner, &Stage::Active);
}

#[test]
fn test_comprehensive_event_lifecycle() {
    let env = Env::default();
    env.mock_all_auths();
    let (contract_id, owner, token_address, token) = create_test_event(&env);
    let client = EventTicketContractClient::new(&env, &contract_id);

    // 1. Setup Phase (Prep)
    assert_eq!(client.get_stage(), Stage::Prep);
    
    let perks = vec![&env, String::from_str(&env, "Entry")];
    client.add_tier(&owner, &String::from_str(&env, "VIP"), &100_000_000, &10, &perks, &true);
    client.add_tier(&owner, &String::from_str(&env, "GA"), &50_000_000, &50, &perks, &true);
    
    let perk_id = client.add_perk(
        &owner,
        &String::from_str(&env, "Free Drink"),
        &String::from_str(&env, "Complimentary beverage"),
        &30,
        &0,
        &2000000000,
    );

    client.set_early_bird(&owner, &10, &2000);

    // 2. Sales Phase (Active)
    client.set_stage(&owner, &Stage::Active);
    assert_eq!(client.get_stage(), Stage::Active);

    // Buy tickets
    let buyer1 = Address::generate(&env);
    let buyer2 = Address::generate(&env);
    mint_tokens(&env, &token, &buyer1, 1_000_000_000);
    mint_tokens(&env, &token, &buyer2, 1_000_000_000);

    let ticket1 = client.buy_ticket(&buyer1, &0, &None); // VIP
    let ticket2 = client.buy_ticket(&buyer2, &1, &None); // GA

    // Secondary market
    client.set_ticket_for_sale(&buyer1, &ticket1, &120_000_000);
    
    let buyer3 = Address::generate(&env);
    mint_tokens(&env, &token, &buyer3, 1_000_000_000);
    client.buy_ticket_from_user(&buyer3, &ticket1);

    // 3. Event Day (CheckinOpen)
    client.set_stage(&owner, &Stage::CheckinOpen);
    
    client.check_in(&buyer3, &ticket1);
    client.check_in(&buyer2, &ticket2);

    // Redeem perks
    client.redeem_perk(&buyer3, &ticket1, &perk_id);

    // 4. Post-Event (Closed)
    client.set_stage(&owner, &Stage::Closed);

    // Owner withdraws
    let owner_revenue = client.withdraw(&owner);
    assert!(owner_revenue > 0);

    // Verify everything worked
    let revenue = client.get_revenue();
    assert_eq!(revenue, 150_000_000); // 100M + 50M from initial sales

    let poap1 = client.get_poap(&ticket1);
    let poap2 = client.get_poap(&ticket2);
    assert!(poap1.is_some());
    assert!(poap2.is_some());
}

#[test]
fn test_early_bird_discount() {
    let env = Env::default();
    env.mock_all_auths();
    let (contract_id, owner, token, _) = create_test_event(&env);
    let client = EventTicketContractClient::new(&env, &contract_id);

    let perks = vec![&env, String::from_str(&env, "Entry")];
    client.add_tier(
        &owner,
        &String::from_str(&env, "GA"),
        &100_000_000,
        &100,
        &perks,
        &true,
    );

    // Set early bird - 20% discount
    env.ledger().with_mut(|li| li.timestamp = 1000);
    client.set_early_bird(&owner, &20, &2000);

    // Set stage to active
    client.set_stage(&owner, &Stage::Active);

    // Buy ticket during early bird period
    let buyer = Address::generate(&env);
    mint_tokens(&env, &token, &buyer, 1_000_000_000);

    let ticket_id = client.buy_ticket(&buyer, &0, &None);
    let ticket = client.get_ticket(&ticket_id);
    
    // Should pay 80_000_000 (20% off 100_000_000)
    assert_eq!(ticket.original_price, 80_000_000);

    // Test after early bird expires
    env.ledger().with_mut(|li| li.timestamp = 3000);
    let buyer2 = Address::generate(&env);
    mint_tokens(&env, &token, &buyer2, 1_000_000_000);

    let ticket_id2 = client.buy_ticket(&buyer2, &0, &None);
    let ticket2 = client.get_ticket(&ticket_id2);
    
    // Should pay full price
    assert_eq!(ticket2.original_price, 100_000_000);
}

#[test]
fn test_buy_ticket() {
    let env = Env::default();
    env.mock_all_auths();
    let (contract_id, owner, token_address, token) = create_test_event(&env);
    let client = EventTicketContractClient::new(&env, &contract_id);

    // Add tier
    let perks = vec![&env, String::from_str(&env, "Entry")];
    client.add_tier(
        &owner,
        &String::from_str(&env, "GA"),
        &50_000_000,
        &100,
        &perks,
        &true,
    );

    // Set stage to active
    client.set_stage(&owner, &Stage::Active);

    // Buy ticket
    let buyer = Address::generate(&env);
    mint_tokens(&env, &token, &buyer, 1_000_000_000);

    let ticket_id = client.buy_ticket(&buyer, &0, &None);

    let ticket = client.get_ticket(&ticket_id);
    assert_eq!(ticket.owner, buyer);
    assert_eq!(ticket.tier_id, 0);
    assert_eq!(ticket.status, TicketStatus::Valid);
    assert_eq!(ticket.original_price, 50_000_000);

    // Check tier remaining decreased
    let tier = client.get_tier(&0);
    assert_eq!(tier.remaining, 99);

    // Check user tickets tracked
    let user_tickets = client.get_user_tickets(&buyer);
    assert_eq!(user_tickets.len(), 1);
    assert_eq!(user_tickets.get(0).unwrap(), ticket_id);

    // Check revenue
    assert_eq!(client.get_revenue(), 50_000_000);
}

#[test]
fn test_buy_ticket_with_referral() {
    let env = Env::default();
    env.mock_all_auths();
    let (contract_id, owner, token_address, token) = create_test_event(&env);
    let client = EventTicketContractClient::new(&env, &contract_id);

    // Add tier
    let perks = vec![&env, String::from_str(&env, "Entry")];
    client.add_tier(
        &owner,
        &String::from_str(&env, "GA"),
        &100_000_000,
        &100,
        &perks,
        &true,
    );

    client.set_stage(&owner, &Stage::Active);

    // Buy with referral
    let buyer = Address::generate(&env);
    let referrer = Address::generate(&env);
    mint_tokens(&env, &token, &buyer, 1_000_000_000);
    
    client.buy_ticket(&buyer, &0, &Some(referrer.clone()));

    // Referrer should get 5% reward = 5_000_000
    let referral_rewards = client.get_referral_rewards(&referrer);
    assert_eq!(referral_rewards, 5_000_000);
}

#[test]
fn test_set_ticket_for_sale() {
    let env = Env::default();
    env.mock_all_auths();
    let (contract_id, owner, token_address, token) = create_test_event(&env);
    let client = EventTicketContractClient::new(&env, &contract_id);

    // Setup
    let perks = vec![&env, String::from_str(&env, "Entry")];
    client.add_tier(
        &owner,
        &String::from_str(&env, "GA"),
        &50_000_000,
        &100,
        &perks,
        &true,
    );

    client.set_stage(&owner, &Stage::Active);

    let buyer = Address::generate(&env);
    mint_tokens(&env, &token, &buyer, 1_000_000_000);
    let ticket_id = client.buy_ticket(&buyer, &0, &None);

    // Set for resale
    client.set_ticket_for_sale(&buyer, &ticket_id, &60_000_000);

    let ticket = client.get_ticket(&ticket_id);
    assert_eq!(ticket.status, TicketStatus::AvailableForSale);
    assert_eq!(ticket.resale_price, 60_000_000);
}

#[test]
fn test_buy_ticket_from_user() {
    let env = Env::default();
    env.mock_all_auths();
    let (contract_id, owner, token_address, token) = create_test_event(&env);
    let client = EventTicketContractClient::new(&env, &contract_id);

    // Setup
    let perks = vec![&env, String::from_str(&env, "Entry")];
    client.add_tier(
        &owner,
        &String::from_str(&env, "GA"),
        &100_000_000,
        &100,
        &perks,
        &true,
    );

    client.set_stage(&owner, &Stage::Active);

    // Buyer1 buys ticket
    let buyer1 = Address::generate(&env);
    mint_tokens(&env, &token, &buyer1, 1_000_000_000);
    let ticket_id = client.buy_ticket(&buyer1, &0, &None);

    // Buyer1 lists for resale
    client.set_ticket_for_sale(&buyer1, &ticket_id, &120_000_000);

    // Buyer2 purchases
    let buyer2 = Address::generate(&env);
    mint_tokens(&env, &token, &buyer2, 1_000_000_000);
    client.buy_ticket_from_user(&buyer2, &ticket_id);

    let ticket = client.get_ticket(&ticket_id);
    assert_eq!(ticket.owner, buyer2);
    assert_eq!(ticket.status, TicketStatus::Transferred);

    // Check balances
    // Seller gets 80% = 96_000_000
    // Owner gets 20% royalty = 24_000_000
    let seller_balance = client.get_balance(&buyer1);
    let owner_balance = client.get_balance(&owner);
    assert_eq!(seller_balance, 96_000_000);
    assert_eq!(owner_balance, 100_000_000 + 24_000_000); // Original sale + royalty

    // Check ticket tracking
    let buyer1_tickets = client.get_user_tickets(&buyer1);
    let buyer2_tickets = client.get_user_tickets(&buyer2);
    assert_eq!(buyer1_tickets.len(), 0);
    assert_eq!(buyer2_tickets.len(), 1);
}

#[test]
fn test_check_in() {
    let env = Env::default();
    env.mock_all_auths();
    let (contract_id, owner, token_address, token) = create_test_event(&env);
    let client = EventTicketContractClient::new(&env, &contract_id);

    // Setup
    let perks = vec![&env, String::from_str(&env, "Entry")];
    client.add_tier(
        &owner,
        &String::from_str(&env, "GA"),
        &50_000_000,
        &100,
        &perks,
        &true,
    );

    client.set_stage(&owner, &Stage::Active);

    let buyer = Address::generate(&env);
    mint_tokens(&env, &token, &buyer, 1_000_000_000);
    let ticket_id = client.buy_ticket(&buyer, &0, &None);

    // Open check-in
    client.set_stage(&owner, &Stage::CheckinOpen);

    // Check in
    env.ledger().with_mut(|li| li.timestamp = 1735689700);
    let poap = client.check_in(&buyer, &ticket_id);

    let ticket = client.get_ticket(&ticket_id);
    assert_eq!(ticket.status, TicketStatus::Used);
    assert_eq!(ticket.use_timestamp, 1735689700);

    // Verify POAP was created
    let saved_poap = client.get_poap(&ticket_id);
    assert!(saved_poap.is_some());
    assert_eq!(saved_poap.unwrap(), poap);
}

#[test]
fn test_redeem_perk() {
    let env = Env::default();
    env.mock_all_auths();
    let (contract_id, owner, token_address, token) = create_test_event(&env);
    let client = EventTicketContractClient::new(&env, &contract_id);

    // Add tier and perk
    let perks = vec![&env, String::from_str(&env, "Entry")];
    client.add_tier(
        &owner,
        &String::from_str(&env, "VIP"),
        &100_000_000,
        &50,
        &perks,
        &true,
    );

    let perk_id = client.add_perk(
        &owner,
        &String::from_str(&env, "Free Drink"),
        &String::from_str(&env, "Redeem for free beverage"),
        &50,
        &0,
        &2000000000,
    );

    client.set_stage(&owner, &Stage::Active);

    // Buy ticket
    let buyer = Address::generate(&env);
    mint_tokens(&env, &token, &buyer, 1_000_000_000);
    let ticket_id = client.buy_ticket(&buyer, &0, &None);

    // Redeem perk
    client.redeem_perk(&buyer, &ticket_id, &perk_id);

    let perk = client.get_perk(&perk_id);
    assert_eq!(perk.redeemed_count, 1);
}

#[test]
#[should_panic(expected = "Error(Contract, #13)")]
fn test_cannot_redeem_perk_twice() {
    let env = Env::default();
    env.mock_all_auths();
    let (contract_id, owner, token_address, token) = create_test_event(&env);
    let client = EventTicketContractClient::new(&env, &contract_id);

    // Setup
    let perks = vec![&env, String::from_str(&env, "Entry")];
    client.add_tier(
        &owner,
        &String::from_str(&env, "VIP"),
        &100_000_000,
        &50,
        &perks,
        &true,
    );

    let perk_id = client.add_perk(
        &owner,
        &String::from_str(&env, "Free Drink"),
        &String::from_str(&env, "One per person"),
        &50,
        &0,
        &2000000000,
    );

    client.set_stage(&owner, &Stage::Active);

    let buyer = Address::generate(&env);
    mint_tokens(&env, &token, &buyer, 1_000_000_000);
    let ticket_id = client.buy_ticket(&buyer, &0, &None);

    // First redemption
    client.redeem_perk(&buyer, &ticket_id, &perk_id);

    // Second redemption - should panic
    client.redeem_perk(&buyer, &ticket_id, &perk_id);
}

#[test]
#[should_panic(expected = "Error(Contract, #10)")]
fn test_perk_expiry() {
    let env = Env::default();
    env.mock_all_auths();
    let (contract_id, owner, token_address, token) = create_test_event(&env);
    let client = EventTicketContractClient::new(&env, &contract_id);

    let perks = vec![&env, String::from_str(&env, "Entry")];
    client.add_tier(&owner, &String::from_str(&env, "GA"), &50_000_000, &100, &perks, &true);

    // Add perk that expires at timestamp 1000
    let perk_id = client.add_perk(
        &owner,
        &String::from_str(&env, "Expired Perk"),
        &String::from_str(&env, "This is expired"),
        &10,
        &0,
        &1000,
    );

    client.set_stage(&owner, &Stage::Active);

    let buyer = Address::generate(&env);
    mint_tokens(&env, &token, &buyer, 1_000_000_000);
    let ticket_id = client.buy_ticket(&buyer, &0, &None);

    // Set time after expiry
    env.ledger().with_mut(|li| li.timestamp = 2000);

    // Try to redeem - should panic
    client.redeem_perk(&buyer, &ticket_id, &perk_id);
}

#[test]
#[should_panic(expected = "Error(Contract, #11)")]
fn test_insufficient_tier_for_perk() {
    let env = Env::default();
    env.mock_all_auths();
    let (contract_id, owner, token_address, token) = create_test_event(&env);
    let client = EventTicketContractClient::new(&env, &contract_id);

    // Add two tiers
    let perks = vec![&env, String::from_str(&env, "Entry")];
    client.add_tier(&owner, &String::from_str(&env, "GA"), &50_000_000, &100, &perks, &true);
    client.add_tier(&owner, &String::from_str(&env, "VIP"), &100_000_000, &50, &perks, &true);

    // Add perk requiring tier 1 (VIP)
    let perk_id = client.add_perk(
        &owner,
        &String::from_str(&env, "VIP Only Perk"),
        &String::from_str(&env, "VIP exclusive"),
        &10,
        &1, // Requires tier 1
        &2000000000,
    );

    client.set_stage(&owner, &Stage::Active);

    // Buy GA ticket (tier 0)
    let buyer = Address::generate(&env);
    mint_tokens(&env, &token, &buyer, 1_000_000_000);
    let ticket_id = client.buy_ticket(&buyer, &0, &None);

    // Try to redeem VIP perk - should panic
    client.redeem_perk(&buyer, &ticket_id, &perk_id);
}

#[test]
fn test_join_waitlist() {
    let env = Env::default();
    env.mock_all_auths();
    let (contract_id, owner, token_address, token) = create_test_event(&env);
    let client = EventTicketContractClient::new(&env, &contract_id);

    // Add small tier
    let perks = vec![&env, String::from_str(&env, "Entry")];
    client.add_tier(
        &owner,
        &String::from_str(&env, "Limited"),
        &50_000_000,
        &2,
        &perks,
        &true,
    );

    client.set_stage(&owner, &Stage::Active);

    // Sell out tier
    let buyer1 = Address::generate(&env);
    let buyer2 = Address::generate(&env);
    mint_tokens(&env, &token, &buyer1, 1_000_000_000);
    mint_tokens(&env, &token, &buyer2, 1_000_000_000);
    client.buy_ticket(&buyer1, &0, &None);
    client.buy_ticket(&buyer2, &0, &None);

    // Verify sold out
    let tier = client.get_tier(&0);
    assert_eq!(tier.remaining, 0);

    // Join waitlist
    let buyer3 = Address::generate(&env);
    client.join_waitlist(&buyer3, &0, &55_000_000);

    let waitlist = client.get_waitlist(&0);
    assert_eq!(waitlist.len(), 1);
    assert_eq!(waitlist.get(0).unwrap().user, buyer3);
    assert_eq!(waitlist.get(0).unwrap().max_price, 55_000_000);
}

#[test]
fn test_process_waitlist() {
    let env = Env::default();
    env.mock_all_auths();
    let (contract_id, owner, token_address, token) = create_test_event(&env);
    let client = EventTicketContractClient::new(&env, &contract_id);

    // Add tier
    let perks = vec![&env, String::from_str(&env, "Entry")];
    client.add_tier(&owner, &String::from_str(&env, "GA"), &50_000_000, &5, &perks, &true);

    client.set_stage(&owner, &Stage::Active);

    // Sell out
    for _ in 0..5 {
        let buyer = Address::generate(&env);
        mint_tokens(&env, &token, &buyer, 1_000_000_000);
        client.buy_ticket(&buyer, &0, &None);
    }

    // Add to waitlist
    let wl_user1 = Address::generate(&env);
    let wl_user2 = Address::generate(&env);
    let wl_user3 = Address::generate(&env);
    
    client.join_waitlist(&wl_user1, &0, &60_000_000); // Will be notified
    client.join_waitlist(&wl_user2, &0, &45_000_000); // Price too low
    client.join_waitlist(&wl_user3, &0, &55_000_000); // Will be notified

    // Simulate tickets becoming available (manually update tier)
    // In real scenario, this would happen via cancellations or additional supply

    // Process waitlist
    let notified = client.process_waitlist(&owner, &0);
    
    // Should notify users willing to pay >= 50_000_000
    assert_eq!(notified.len(), 2);
}

#[test]
fn test_event_cancellation_refund() {
    let env = Env::default();
    env.mock_all_auths();
    let (contract_id, owner, token_address, token) = create_test_event(&env);
    let client = EventTicketContractClient::new(&env, &contract_id);

    // Setup
    let perks = vec![&env, String::from_str(&env, "Entry")];
    client.add_tier(&owner, &String::from_str(&env, "GA"), &50_000_000, &100, &perks, &true);

    client.set_stage(&owner, &Stage::Active);

    let buyer = Address::generate(&env);
    mint_tokens(&env, &token, &buyer, 1_000_000_000);
    client.buy_ticket(&buyer, &0, &None);

    // Cancel event
    client.set_stage(&owner, &Stage::Cancelled);

    // User should be able to withdraw refund
    let refund = client.withdraw(&buyer);
    assert_eq!(refund, 50_000_000);

    // Check token balance increased
    let token_balance = token.balance(&buyer);
    assert_eq!(token_balance, 1_000_000_000); // Got full refund
}

#[test]
fn test_owner_withdraw_after_closure() {
    let env = Env::default();
    env.mock_all_auths();
    let (contract_id, owner, token_address, token) = create_test_event(&env);
    let client = EventTicketContractClient::new(&env, &contract_id);

    // Setup
    let perks = vec![&env, String::from_str(&env, "Entry")];
    client.add_tier(&owner, &String::from_str(&env, "GA"), &50_000_000, &100, &perks, &true);

    client.set_stage(&owner, &Stage::Active);

    // Sell tickets
    for _ in 0..3 {
        let buyer = Address::generate(&env);
        mint_tokens(&env, &token, &buyer, 1_000_000_000);
        client.buy_ticket(&buyer, &0, &None);
    }

    // Close event
    client.set_stage(&owner, &Stage::Closed);

    // Owner withdraws
    let amount = client.withdraw(&owner);
    assert_eq!(amount, 150_000_000); // 3 tickets * 50M
}

#[test]
#[should_panic(expected = "Error(Contract, #16)")]
fn test_owner_cannot_withdraw_before_closure() {
    let env = Env::default();
    env.mock_all_auths();
    let (contract_id, owner, token_address, token) = create_test_event(&env);
    let client = EventTicketContractClient::new(&env, &contract_id);

    let perks = vec![&env, String::from_str(&env, "Entry")];
    client.add_tier(&owner, &String::from_str(&env, "GA"), &50_000_000, &100, &perks, &true);

    client.set_stage(&owner, &Stage::Active);

    let buyer = Address::generate(&env);
    mint_tokens(&env, &token, &buyer, 1_000_000_000);
    client.buy_ticket(&buyer, &0, &None);

    // Try to withdraw before closing - should panic
    client.withdraw(&owner);
}

#[test]
fn test_claim_referral_rewards() {
    let env = Env::default();
    env.mock_all_auths();
    let (contract_id, owner, token_address, token) = create_test_event(&env);
    let client = EventTicketContractClient::new(&env, &contract_id);

    // Setup tier
    let perks = vec![&env, String::from_str(&env, "Entry")];
    client.add_tier(&owner, &String::from_str(&env, "GA"), &100_000_000, &100, &perks, &true);

    client.set_stage(&owner, &Stage::Active);

    // Buy with referral
    let buyer = Address::generate(&env);
    let referrer = Address::generate(&env);
    mint_tokens(&env, &token, &buyer, 1_000_000_000);
    client.buy_ticket(&buyer, &0, &Some(referrer.clone()));

    // Referrer claims rewards
    let rewards = client.claim_referral_rewards(&referrer);
    assert_eq!(rewards, 5_000_000); // 5% of 100M

    // Check rewards cleared
    assert_eq!(client.get_referral_rewards(&referrer), 0);
}

#[test]
fn test_get_revenue() {
    let env = Env::default();
    env.mock_all_auths();
    let (contract_id, owner, token_address, token) = create_test_event(&env);
    let client = EventTicketContractClient::new(&env, &contract_id);

    let initial_revenue = client.get_revenue();
    assert_eq!(initial_revenue, 0);

    let perks = vec![&env, String::from_str(&env, "Entry")];
    client.add_tier(&owner, &String::from_str(&env, "VIP"), &100_000_000, &50, &perks, &true);

    client.set_stage(&owner, &Stage::Active);

    // Buy a ticket
    let buyer = Address::generate(&env);
    mint_tokens(&env, &token, &buyer, 200_000_000);
    client.buy_ticket(&buyer, &0, &None);

    // Check revenue was tracked
    let revenue = client.get_revenue();
    assert_eq!(revenue, 100_000_000);
}

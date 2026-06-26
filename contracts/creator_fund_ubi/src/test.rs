#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, token, Address, Env, Map};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DataKey {
    Admin,          // Stores the administrator's account address
    Token,          // Stores the stablecoin token contract address (USDC)
    StipendAmount,  // Stores the baseline digital dollar amount distributed per cycle
    Creators,       // Maps creator addresses to validation states (Map<Address, bool>)
}

#[contract]
pub struct CreatorFundUBI;

#[contractimpl]
impl CreatorFundUBI {
    // Sets up the initial pool configurations including the admin, stablecoin contract, and baseline payout amount
    pub fn initialize(env: Env, admin: Address, token: Address, stipend_amount: i128) {
        assert!(!env.storage().instance().has(&DataKey::Admin), "Already initialized");
        
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::Token, &token);
        env.storage().instance().set(&DataKey::StipendAmount, &stipend_amount);
        
        let initial_creators: Map<Address, bool> = Map::new(&env);
        env.storage().instance().set(&DataKey::Creators, &initial_creators);
    }

    // Adds a localized digital artist or gig worker to the verified UBI stipend registry
    pub fn add_creator(env: Env, creator: Address) {
        let admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        admin.require_auth();

        let mut creators: Map<Address, bool> = env.storage().instance().get(&DataKey::Creators).unwrap();
        creators.set(creator.clone(), true);
        env.storage().instance().set(&DataKey::Creators, &creators);
    }

    // Automatically routes the baseline monthly stablecoin stipend from the contract pool to a verified creator
    pub fn distribute_stipend(env: Env, creator: Address) {
        let creators: Map<Address, bool> = env.storage().instance().get(&DataKey::Creators).unwrap();
        assert!(creators.get(creator.clone()).unwrap_or(false), "Recipient is not a verified creator");

        let token_addr: Address = env.storage().instance().get(&DataKey::Token).unwrap();
        let stipend_amount: i128 = env.storage().instance().get(&DataKey::StipendAmount).unwrap();
        
        let token_client = token::Client::new(&env, &token_addr);
        
        // Atomically transfers the stipend amount directly from the contract address to the creator
        token_client.transfer(&env.current_contract_address(), &creator, &stipend_amount);
    }
}
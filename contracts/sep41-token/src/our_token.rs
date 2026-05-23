use soroban_sdk::{contract, contractimpl, Address, Env, IntoVal, String, MuxedAddress};

use crate::{
    error::ContractError,
    events::{Approval, Burn, Transfer},
    storage::{AllowanceKey, DataKey},
    token_trait::TokenInterface,
};

#[contract]
pub struct SibToken;

#[contractimpl]
impl SibToken {
    pub fn __init__(env: Env, admin: Address, initial_supply: i128, max_supply: i128) {
        env.storage().instance().set(&DataKey::Paused, &false);
        env.storage().instance().set(&DataKey::MaxSupply, &max_supply);
        env.storage().instance().set(&DataKey::TotalSupply, &initial_supply);
        Self::mint(env, admin, initial_supply);
    }
    pub fn balance(env: Env, id: Address) -> i128 {
        env.storage()
            .persistent()
            .get(&DataKey::Balance(id))
            .unwrap_or(0)
    }

    pub fn allowance(env: Env, from: Address, spender: Address) -> i128 {
        env.storage()
            .persistent()
            .get(&DataKey::Allowance(AllowanceKey { from, spender }))
            .unwrap_or(0)
    }

    pub fn approve(
        env: Env,
        from: Address,
        spender: Address,
        amount: i128,
        live_until_ledger: u32,
    ) -> Result<(), ContractError> {
        from.require_auth();

        let from_balance = Self::balance(env.clone(), from.clone());

        if from_balance < amount {
            return Err(ContractError::InsufficientFunds);
        }

        let key = DataKey::Allowance(AllowanceKey {
            from: from.clone(),
            spender: spender.clone(),
        });

        env.storage().persistent().set(&key, &amount);

        Approval {
            from,
            spender,
            amount: amount.try_into().unwrap(),
            live_until_ledger: live_until_ledger.into_val(&env),
        }
        .publish(&env);

        Ok(())
    }

    pub fn transfer(
        env: Env,
        from: Address,
        to: MuxedAddress,
        amount: i128,
    ) {
        from.require_auth();
        
        // Check if contract is paused
        let paused = env.storage().instance().get(&DataKey::Paused).unwrap_or(false);
        if paused {
            panic!("contract is paused");
        }
        
        let sender_balance = Self::balance(env.clone(), from.clone());

        if sender_balance < amount {
            panic!("insufficient balance");
        }

        let to_address = to.address();

        let receiver_balance = Self::balance(env.clone(), to_address.clone());

        env.storage()
            .persistent()
            .set(&DataKey::Balance(from.clone()), &(sender_balance - amount));

        env.storage()
            .persistent()
            .set(&DataKey::Balance(to_address.clone()), &(receiver_balance + amount));

        Transfer {
            from,
            to: to_address,
            amount: amount.try_into().unwrap(),
        }
        .publish(&env);
    }

    pub fn decimals(_env: Env) -> u32 {
        18
    }

    pub fn name(env: Env) -> String {
        String::from_str(&env, "SibToken")
    }

    pub fn symbol(env: Env) -> String {
        String::from_str(&env, "SIB")
    }

    pub fn transfer_from(
        env: Env,
        spender: Address,
        from: Address,
        to: Address,
        amount: i128,
    ) {
        spender.require_auth();
        
        // Check if contract is paused
        let paused = env.storage().instance().get(&DataKey::Paused).unwrap_or(false);
        if paused {
            panic!("contract is paused");
        }
        
        let allowance = Self::allowance(env.clone(), from.clone(), spender.clone());
        
        if allowance < amount {
            panic!("insufficient allowance");
        }
        
        let sender_balance = Self::balance(env.clone(), from.clone());
        
        if sender_balance < amount {
            panic!("insufficient balance");
        }
        
        let receiver_balance = Self::balance(env.clone(), to.clone());
        
        // Update allowance
        let new_allowance = allowance - amount;
        env.storage().persistent().set(
            &DataKey::Allowance(AllowanceKey {
                from: from.clone(),
                spender: spender.clone(),
            }),
            &new_allowance,
        );
        
        // Update balances
        env.storage()
            .persistent()
            .set(&DataKey::Balance(from.clone()), &(sender_balance - amount));
        
        env.storage()
            .persistent()
            .set(&DataKey::Balance(to.clone()), &(receiver_balance + amount));
        
        Transfer {
            from,
            to,
            amount: amount.try_into().unwrap(),
        }
        .publish(&env);
    }
    
    pub fn burn(env: Env, from: Address, amount: i128) {
        from.require_auth();
        
        let balance = Self::balance(env.clone(), from.clone());
        
        if balance < amount {
            panic!("insufficient balance");
        }
        
        env.storage()
            .persistent()
            .set(&DataKey::Balance(from.clone()), &(balance - amount));
        
        Burn {
            from,
            amount: amount.try_into().unwrap(),
        }
        .publish(&env);
    }
    
    pub fn burn_from(env: Env, spender: Address, from: Address, amount: i128) {
        spender.require_auth();
        
        let allowance = Self::allowance(env.clone(), from.clone(), spender.clone());
        
        if allowance < amount {
            panic!("insufficient allowance");
        }
        
        let balance = Self::balance(env.clone(), from.clone());
        
        if balance < amount {
            panic!("insufficient balance");
        }
        
        // Update allowance
        let new_allowance = allowance - amount;
        env.storage().persistent().set(
            &DataKey::Allowance(AllowanceKey {
                from: from.clone(),
                spender: spender.clone(),
            }),
            &new_allowance,
        );
        
        // Update balance
        env.storage()
            .persistent()
            .set(&DataKey::Balance(from.clone()), &(balance - amount));
        
        Burn {
            from,
            amount: amount.try_into().unwrap(),
        }
        .publish(&env);
    }
    
    pub fn mint(env: Env, to: Address, amount: i128) {
        // Check max supply
        let current_supply = env.storage().instance().get(&DataKey::TotalSupply).unwrap_or(0);
        let max_supply = env.storage().instance().get(&DataKey::MaxSupply).unwrap_or(i128::MAX);
        
        if current_supply + amount > max_supply {
            panic!("exceeds max supply");
        }
        
        let balance = Self::balance(env.clone(), to.clone());
        
        env.storage()
            .persistent()
            .set(&DataKey::Balance(to.clone()), &(balance + amount));
        
        // Update total supply
        env.storage().instance().set(&DataKey::TotalSupply, &(current_supply + amount));
    
        Transfer {
            from: to.clone(),
            to,
            amount: amount.try_into().unwrap(),
        }
        .publish(&env);
    }
    
    pub fn pause(env: Env, admin: Address) {
        admin.require_auth();
        env.storage().instance().set(&DataKey::Paused, &true);
    }
    
    pub fn unpause(env: Env, admin: Address) {
        admin.require_auth();
        env.storage().instance().set(&DataKey::Paused, &false);
    }
    
    pub fn is_paused(env: Env) -> bool {
        env.storage().instance().get(&DataKey::Paused).unwrap_or(false)
    }
    
    pub fn get_total_supply(env: Env) -> i128 {
        env.storage().instance().get(&DataKey::TotalSupply).unwrap_or(0)
    }
    
    pub fn get_max_supply(env: Env) -> i128 {
        env.storage().instance().get(&DataKey::MaxSupply).unwrap_or(i128::MAX)
    }
}

impl TokenInterface for SibToken {
    fn allowance(env: Env, from: Address, spender: Address) -> i128 {
        SibToken::allowance(env, from, spender)
    }

    fn approve(env: Env, from: Address, spender: Address, amount: i128, live_until_ledger: u32) {
        SibToken::approve(env, from, spender, amount, live_until_ledger).unwrap();
    }

    fn balance(env: Env, id: Address) -> i128 {
        SibToken::balance(env, id)
    }

    fn transfer(env: Env, from: Address, to: MuxedAddress, amount: i128) {
        SibToken::transfer(env, from, to, amount);
    }

    fn transfer_from(env: Env, spender: Address, from: Address, to: Address, amount: i128) {
        SibToken::transfer_from(env, spender, from, to, amount);
    }

    fn burn(env: Env, from: Address, amount: i128) {
        SibToken::burn(env, from, amount);
    }

    fn burn_from(env: Env, spender: Address, from: Address, amount: i128) {
        SibToken::burn_from(env, spender, from, amount);
    }

    fn decimals(env: Env) -> u32 {
        SibToken::decimals(env)
    }

    fn name(env: Env) -> String {
        SibToken::name(env)
    }

    fn symbol(env: Env) -> String {
        SibToken::symbol(env)
    }
}

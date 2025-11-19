#![no_std]
use soroban_sdk::{contract, contractimpl, symbol_short, Address, Env, Map, String};

#[contract]
pub struct Contract;

#[contractimpl]
impl Contract {
    // Set status message
    pub fn set_status(env: Env, address: Address, message: String) {
        let key = symbol_short!("status");
        let mut status_map: Map<Address, String> = env
            .storage()
            .instance()
            .get(&key)
            .unwrap_or(Map::new(&env));
        
        status_map.set(address.clone(), message);
        env.storage().instance().set(&key, &status_map);
    }

    // Get status message
    pub fn get_status(env: Env, address: Address) -> String {
        let key = symbol_short!("status");
        let status_map: Map<Address, String> = env
            .storage()
            .instance()
            .get(&key)
            .unwrap_or(Map::new(&env));
        
        status_map.get(address).unwrap_or(String::from_str(&env, ""))
    }
}

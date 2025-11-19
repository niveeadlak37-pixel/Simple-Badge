#![no_std]
use soroban_sdk::{contract, contractimpl, symbol_short, Address, Env, Map, String};

#[contract]
pub struct Contract;

#[contractimpl]
impl Contract {
    // Issue badge
    pub fn issue_badge(env: Env, address: Address, badge: String) {
        let key = symbol_short!("badges");
        let mut badges_map: Map<Address, String> = env
            .storage()
            .instance()
            .get(&key)
            .unwrap_or(Map::new(&env));
        
        badges_map.set(address.clone(), badge);
        env.storage().instance().set(&key, &badges_map);
    }

    // Get badge
    pub fn get_badge(env: Env, address: Address) -> String {
        let key = symbol_short!("badges");
        let badges_map: Map<Address, String> = env
            .storage()
            .instance()
            .get(&key)
            .unwrap_or(Map::new(&env));
        
        badges_map.get(address).unwrap_or(String::from_str(&env, ""))
    }
}

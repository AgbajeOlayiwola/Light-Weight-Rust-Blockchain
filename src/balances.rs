use std::collections::BTreeMap;
use num::traits::{Zero, CheckedSub, CheckedAdd};


pub trait Config: crate::system::Config {
    type Balance: Zero + CheckedSub + CheckedAdd + Copy;
}
#[derive(Debug)]
pub struct Pallet <T:Config>{
    balances: BTreeMap<T::AccountId, T::Balance>,

}
impl <T:Config> Pallet <T>{

    pub fn new() -> Self {
        Self {
            balances: BTreeMap::new(),
        }
    }
    pub fn set_balance (&mut self, who:T::AccountId, amount: T::Balance) {
    self.balances.insert(who, amount);
    }
    pub fn balance(&self, who: &T::AccountId) -> T::Balance {
        *self.balances.get(who).unwrap_or(&T::Balance::zero())
    }
    pub fn transfers(&mut self, caller:T::AccountId, to: T::AccountId, amount: T::Balance) -> Result <(), &'static str> {
        let caller_balance = self.balance(&caller);
        let to_balance = self.balance(&to);
        let new_caller_balance = caller_balance.checked_sub(&amount).ok_or("Insufficient balance")?;
        let new_to_balance = to_balance.checked_add(&amount).ok_or("Overflow")?;
        self.set_balance(caller, new_caller_balance);
        self.set_balance(to, new_to_balance);
        Ok(())
    }
}

// #[test]
// fn init_balances()  {
//     let mut balances = balances::Pallet::new();
//     assert_eq!(balances.balance(&"Alice".to_string()),0);
//     balances.set_balance("Alice".to_string(), 1000);
//     assert_eq!(balances.balance(&"Alice".to_string()), 1000);
//     assert_eq!(balances.balance(&"Bob".to_string()), 0);
// }
#[cfg(test)]
mod tests {
    use crate::system;

    use super::*;
    struct TestConfig;
    impl system::Config for TestConfig {
        type AccountId = String;
        type Nonce = u32;
        type BlockNumber = u32;
    }
    impl super::Config for TestConfig {
        type Balance = u128;
    }
#[test]
fn transfer_balances()  {
    let mut balances: super::Pallet<TestConfig> = super::Pallet::new();
    balances.set_balance("Alice".to_string(), 1000);
    balances.transfers("Alice".to_string(), "Bob".to_string(), 500).unwrap();
    assert_eq!(balances.balance(&"Alice".to_string()), 500);
    assert_eq!(balances.balance(&"Bob".to_string()), 500);
}
}
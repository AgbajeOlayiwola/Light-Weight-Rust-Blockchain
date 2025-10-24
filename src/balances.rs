use std::collections::BTreeMap;
use num::traits::{Zero, CheckedSub, CheckedAdd};


#[derive(Debug)]
pub struct Pallet <AccountId, Balance>{
    balances: BTreeMap<AccountId, Balance>,

}
impl <AccountId, Balance> Pallet <AccountId, Balance>
where 
    AccountId: Ord + Clone,
    Balance: Zero + CheckedSub + CheckedAdd + Copy,
{
    pub fn new() -> Self {
        Self {
            balances: BTreeMap::new(),
        }
    }
    pub fn set_balance (&mut self, who: AccountId, amount: Balance) {
    self.balances.insert(who, amount);
    }
    pub fn balance(&self, who: &AccountId) -> Balance {
        *self.balances.get(who).unwrap_or(&Balance::zero())
    }
    pub fn transfers(&mut self, caller: AccountId, to: AccountId, amount: Balance) -> Result <(), &'static str> {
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
    use super::*;
#[test]
fn transfer_balances()  {
    let mut balances = super::Pallet::new();
 
    balances.set_balance("Alice".to_string(), 1000);
    balances.transfers("Alice".to_string(), "Bob".to_string(), 500).unwrap();
    assert_eq!(balances.balance(&"Alice".to_string()), 500);
    assert_eq!(balances.balance(&"Bob".to_string()), 500);
}
}
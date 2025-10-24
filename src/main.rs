mod balances;
mod system;

mod types {
    pub type Balance = u128;
    pub type AccountId = String;
    pub type Nonce = u32;
    pub type BlockNumber = u32;
}

impl system::Config for Runtime {
    type AccountId = types::AccountId;
    type Nonce = types::Nonce;
    type BlockNumber = types::BlockNumber;
}
impl balances::Config for Runtime {
    type Balance = types::Balance;
}

#[derive(Debug)]
pub struct Runtime {
    system: system::Pallet<Runtime>,
    balances: balances::Pallet<Runtime>,
}
impl Runtime {
    fn new() -> Self{
        Self {
            system: system::Pallet::new(),
            balances: balances::Pallet::new(),
        }
    }

}
fn main() {
    let mut runtime = Runtime::new();
    let alice = String::from("Alice");
    let bob = String::from("Bob");
    let charlie = String::from("Charlie");
    runtime.balances.set_balance(alice.clone(), 1000);
    runtime.system.inc_block_number();
    assert_eq!(runtime.system.block_number(), 1);
    runtime.system.inc_nonce(&alice.clone());
    let _ = runtime.balances.transfers(alice.clone(), bob.clone(), 200).map_err(|e| println!("Transfer failed: {}", e));
    println!("{:#?}", runtime);
}


#[test]
fn init_balances()  {
    let mut balances = balances::Pallet::new();
    assert_eq!(balances.balance(&"Alice".to_string()),0);
    balances.set_balance("Alice".to_string(), 1000);
    assert_eq!(balances.balance(&"Alice".to_string()), 1000);
    assert_eq!(balances.balance(&"Bob".to_string()), 0);
}
#[test]
fn fail_test() {
    assert_eq!(1, 2);
}
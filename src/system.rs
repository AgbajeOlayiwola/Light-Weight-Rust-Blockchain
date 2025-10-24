use std::{collections::BTreeMap, ops::AddAssign};
use num::traits::{Zero, CheckedAdd, One, CheckedSub};






pub trait Config {
    type AccountId: Ord + Clone;
   type Nonce: Zero + One + CheckedAdd + Copy;
    type BlockNumber: Ord + Clone + One + Zero + CheckedAdd + Copy + AddAssign;
}
#[derive(Debug)]
pub struct Pallet <T: Config>  {
    block_number: T::BlockNumber,
    nonce: BTreeMap<T::AccountId, T::Nonce>,
}

impl <T: Config>  Pallet <T> 
{
    pub fn new() -> Self {
          Self {
            block_number: T::BlockNumber::zero(),
            nonce: BTreeMap::new(),
        }
    }
    pub fn block_number(&self) -> T::BlockNumber {
        self.block_number
   
    }
    pub fn inc_block_number(&mut self){
     self.block_number = T::BlockNumber::one();
    }
    pub fn inc_nonce(&mut self, who: &T::AccountId) {

        let nonce = *self.nonce.get(&who).unwrap_or(&T::Nonce::zero());
        let new_nonce = nonce.checked_add(&T::Nonce::one()).unwrap();
        self.nonce.insert(who.clone(), new_nonce);
    }
    pub fn get_nonce(&self, who: &T::AccountId) -> T::Nonce {
        *self.nonce.get(who).unwrap_or(&T::Nonce::zero())
    }

  
}
  #[cfg(test)]
    mod tests {
        struct TestConfig;
        impl super::Config for TestConfig {
            type AccountId = String;
            type Nonce = u32;
            type BlockNumber = u32;
        }
        fn init_system() {
            let mut system: super::Pallet <TestConfig> = super::Pallet::new();
            assert_eq!(system.block_number(), 0);
        }
        #[test]
        fn inc_block_number() {
            let mut system: super::Pallet <TestConfig> = super::Pallet::new();
            assert_eq!(system.block_number(), 0);
            system.inc_block_number();
            assert_eq!(system.block_number(), 1);
        }
        #[test]
        fn inc_nonce() {
            let mut system: super::Pallet<TestConfig> = super::Pallet::new();
            let alice = String::from("Alice");
            assert_eq!(system.nonce.get(&"Alice".to_string()), None);
            system.inc_nonce(&alice);
            assert_eq!(system.get_nonce(&alice), 1);
        }
    }
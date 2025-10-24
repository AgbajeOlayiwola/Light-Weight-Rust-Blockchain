# RSM - Rust State Machine

A lightweight blockchain runtime implementation in Rust, demonstrating core blockchain concepts including account management, balance tracking, and state transitions.

## Overview

RSM is a minimal state machine runtime that implements fundamental blockchain primitives. It features a modular pallet-based architecture inspired by Substrate, showcasing how blockchain runtimes manage state and execute transactions.

## Features

- **System Pallet**: Core blockchain functionality
  - Block number tracking and incrementing
  - Account nonce management
  - Generic type support for flexibility

- **Balances Pallet**: Token balance management
  - Account balance storage using BTreeMap
  - Safe balance transfers with overflow protection
  - CheckedAdd/CheckedSub for arithmetic safety

- **Modular Architecture**: Clean separation of concerns with trait-based configuration

## Project Structure

```
rsm/
├── src/
│   ├── main.rs       # Runtime composition and example usage
│   ├── system.rs     # System pallet implementation
│   └── balances.rs   # Balances pallet implementation
├── Cargo.toml
└── README.md
```

## Core Components

### System Pallet

Manages fundamental blockchain state:
- Block number progression
- Account nonces for replay protection
- Generic over `AccountId`, `Nonce`, and `BlockNumber` types

### Balances Pallet

Handles token balances and transfers:
- Generic account balances storage
- Safe arithmetic operations preventing overflows
- Transfer validation and execution

### Runtime

Composes pallets into a unified runtime with defined types:
- `AccountId`: String
- `Balance`: u128
- `Nonce`: u32
- `BlockNumber`: u32

## Usage

### Running the Example

```bash
cargo run
```

This will execute a demo showing:
1. Setting Alice's balance to 1000
2. Incrementing the block number
3. Incrementing Alice's nonce
4. Transferring 200 tokens from Alice to Bob
5. Displaying the final runtime state

### Running Tests

```bash
cargo test
```

## Example

```rust
// Create a new runtime instance
let mut runtime = Runtime::new();

// Setup accounts
let alice = String::from("Alice");
let bob = String::from("Bob");

// Set initial balance
runtime.balances.set_balance(alice.clone(), 1000);

// Progress the blockchain
runtime.system.inc_block_number();
assert_eq!(runtime.system.block_number(), 1);

// Increment account nonce
runtime.system.inc_nonce(&alice);

// Transfer tokens
runtime.balances.transfers(alice.clone(), bob.clone(), 200)
    .map_err(|e| println!("Transfer failed: {}", e));
```

## API Reference

### System Pallet

```rust
// Create new system pallet
pub fn new() -> Self

// Get current block number
pub fn block_number(&self) -> BlockNumber

// Increment block number by one
pub fn inc_block_number(&mut self)

// Increment account nonce
pub fn inc_nonce(&mut self, who: &AccountId)

// Get account nonce
pub fn get_nonce(&self, who: &AccountId) -> Nonce
```

### Balances Pallet

```rust
// Create new balances pallet
pub fn new() -> Self

// Set account balance
pub fn set_balance(&mut self, who: AccountId, amount: Balance)

// Get account balance
pub fn balance(&self, who: &AccountId) -> Balance

// Transfer tokens between accounts
pub fn transfers(&mut self, caller: AccountId, to: AccountId, amount: Balance) -> Result<(), &'static str>
```

## Dependencies

- `num = "0.4.3"` - Numeric traits for safe arithmetic operations

## Technical Details

- Uses `BTreeMap` for deterministic state storage
- Implements checked arithmetic to prevent overflows
- Generic type system allows flexible runtime configuration
- Trait bounds ensure type safety and required operations

## Development

### Building

```bash
cargo build
```

### Testing

```bash
cargo test
```

### Linting

```bash
cargo clippy
```

## License

This project is open source and available for educational purposes.

## Acknowledgments

Inspired by the Substrate framework's pallet-based architecture.

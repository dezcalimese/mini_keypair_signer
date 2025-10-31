# Mini Keypair Signer

A Rust implementation of a simple keypair signer module that generates cryptographic keypairs and provides signing/verification functionality for messages.

## Overview

This project implements a minimal cryptographic signing system that:
- Generates random 32-byte keypairs (private and public keys)
- Signs messages using SHA-256 hashing
- Verifies message signatures
- Supports JSON serialization/deserialization
- Includes a command-line interface for testing

## Project Structure

```
mini_keypair_signer/
├── Cargo.toml          # Project dependencies
├── Makefile            # Convenience commands
├── README.md           # This file
└── src/
    └── main.rs         # Main implementation and tests
```

## Implementation Details

### 1. Keypair Structure

The `Keypair` struct stores both private and public keys as byte vectors:

```rust
pub struct Keypair {
    pub private_key: Vec<u8>,
    pub public_key: Vec<u8>,
}
```

**Key Generation:**
- Private key: Random 32-byte value generated using `rand::Rng`
- Public key: Derived from the private key using SHA-256 hash

### 2. Signer Trait

The `Signer` trait defines the core signing and verification interface:

```rust
pub trait Signer {
    fn sign(&self, msg: &[u8]) -> Vec<u8>;
    fn verify(&self, msg: &[u8], sig: &[u8]) -> bool;
}
```

Implemented for `Keypair`, allowing polymorphic usage of signing functionality.

### 3. Core Functionality

#### `Keypair::generate()`
- Generates a random 32-byte private key using `rand::Rng`
- Derives a 32-byte public key by hashing the private key with SHA-256
- Returns a new `Keypair` instance

#### `sign(&self, msg: &[u8]) -> Vec<u8>`
- Computes SHA-256 hash of the concatenation: `msg || private_key`
- Returns the signature as a byte vector

#### `verify(&self, msg: &[u8], sig: &[u8]) -> bool`
- Recomputes the signature using the same method (`SHA-256(msg || private_key)`)
- Compares the recomputed signature with the provided signature
- Returns `true` if they match, `false` otherwise

## Requirements Status

✅ **All Core Requirements Implemented:**

- [x] Keypair Structure with `private_key` and `public_key`
- [x] Signer trait implementation
- [x] `Keypair::generate()` method with random 32-byte keys
- [x] `sign()` method using SHA-256 hash concatenation
- [x] `verify()` method with signature recomputation
- [x] Unit tests for successful sign/verify
- [x] Unit test for verification failure on message change

✅ **Bonus Features Implemented:**

- [x] `serde::Serialize` and `Deserialize` for JSON export/import
- [x] CLI that generates keypair and signs sample messages

## Dependencies

- `rand = "0.9.2"` - Random number generation for key creation
- `sha2 = "0.10.9"` - SHA-256 hashing algorithm
- `serde = "1.0.228"` - Serialization framework (with derive feature)
- `serde_json = "1.0"` - JSON serialization support

## Usage

### Running Tests

```bash
cargo test
```

The test suite includes:
- `test_generate_creates_keys`: Verifies keypair generation produces valid keys
- `test_sign_and_verify_success`: Tests successful signing and verification
- `test_message_change`: Ensures verification fails when message is altered

### Using the CLI

Generate a keypair and sign a message:

```bash
cargo run -- "your message here"
```

Or using the Makefile:

```bash
make run
```

The CLI will:
1. Generate a new keypair
2. Sign the provided message
3. Display the signature
4. Verify the signature
5. Demonstrate JSON serialization/deserialization

### Using as a Library

```rust
use mini_keypair_signer::{Keypair, Signer};

// Generate a keypair
let keypair = Keypair::generate();

// Sign a message
let message = b"Hello, World!";
let signature = keypair.sign(message);

// Verify the signature
let is_valid = keypair.verify(message, &signature);
assert!(is_valid);

// Serialize to JSON
let json = serde_json::to_string(&keypair)?;
```

## Building

```bash
cargo build          # Debug build
cargo build --release # Optimized release build
```

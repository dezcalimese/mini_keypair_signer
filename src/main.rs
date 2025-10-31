use rand::Rng; 
use sha2::{Sha256, Digest};
use serde::{Serialize, Deserialize};
use std::env;

#[derive(Serialize, Deserialize, Debug)]
pub struct Keypair {
    pub private_key: Vec<u8>,
    pub public_key: Vec<u8>,
}

pub trait Signer {
    fn sign(&self, msg: &[u8]) -> Vec<u8>;
    fn verify(&self, msg: &[u8], sig: &[u8]) -> bool;
}

/// defining methods that only belong to Keypair
impl Keypair {
    pub fn generate() -> Self {
        // first, generate private key
        let mut private_key: Vec <u8> = vec![0u8; 32];
        let mut rng = rand::rng();
        rng.fill(&mut private_key[..]);

        // then derive pub key from the private key 
        let mut hasher = Sha256::new();
        hasher.update(&private_key);
        let public_key = hasher.finalize().to_vec();

        Self {
            private_key,
            public_key
        }
    }
}

/// implementing the Signer trait to use Keypair polymorphically
impl Signer for Keypair {
    fn sign(&self, msg: &[u8]) -> Vec<u8> {
        // computing hash
        let mut hasher = Sha256::new();
        hasher.update(&msg);
        hasher.update(&self.private_key);
        let signature = hasher.finalize().to_vec();
        signature
    }

    fn verify(&self, msg: &[u8], sig: &[u8]) -> bool {
        // recomputing same hash
        let mut hasher = Sha256::new();
        hasher.update(&msg);
        hasher.update(&self.private_key);
        let recomputed_hash = hasher.finalize().to_vec();
        // equality check
        if recomputed_hash == sig {
            return true;
        }
        false
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();

    // guarding against runtime panic
    if args.len() < 2 {
        println!("Usage: cargo run -- <message>");
        return;
    }

    let keypair = Keypair::generate();
    println!("Keys generated!");
    let msg = args[1].as_bytes();
    let sig = keypair.sign(msg);
    println!("Signature: {:?}", sig);
    println!("Verified: {}", keypair.verify(msg, &sig));
    let serialized = serde_json::to_string(&keypair).unwrap();
    println!("Serialized: {}", serialized);
    let deserialized: Keypair = serde_json::from_str(&serialized).unwrap();
    println!("Deserialized: {:?}", deserialized);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_creates_keys() {
        let keypair = Keypair::generate();
        let mut hasher = Sha256::new();
        hasher.update(&keypair.private_key);
        let expected_pub = hasher.finalize().to_vec();
        assert_eq!(keypair.public_key, expected_pub);
        assert_eq!(keypair.private_key.len(), 32);
        assert_eq!(keypair.public_key.len(), 32);
        assert_ne!(keypair.private_key, keypair.public_key);
    }

    #[test]
    fn test_sign_and_verify_success() {
        let keypair = Keypair::generate();
        let msg = b"test this out";
        let sig = keypair.sign(msg);
        assert!(keypair.verify(msg, &sig));
    }

    #[test]
    fn test_message_change() {
        let keypair = Keypair::generate();
        let msg = b"another test";
        let other_msg = b"another text";
        let sig = keypair.sign(msg);
        assert!(!keypair.verify(other_msg, &sig));
    }
}
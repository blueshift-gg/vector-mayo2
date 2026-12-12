//! The MAYO-2 (NIST round 3) verifier for Vector accounts: its address and
//! its lengths.
//!
//! An account is created with the public key, and the verifier adds the key
//! expanded: [`IDENTITY_LEN`] bytes in all, the length that
//! `create_initialize_instructions` takes. A signature is over
//! `"vector:" || message`.
#![no_std]

use solana_address::declare_id;

// A placeholder until the program has its deployment key.
declare_id!("AFfnHqi4QiMkAYgT1dzDNVmETcdyKAZtZFzujjq4K7hx");

/// Length of a public key: what an account is created with.
pub const PUBLIC_KEY_LEN: usize = 2_928;

/// Length of the identity: the public key, then the prepared key.
pub const IDENTITY_LEN: usize = PUBLIC_KEY_LEN + 119_712;

/// Length of a signature.
pub const SIGNATURE_LEN: usize = 239;

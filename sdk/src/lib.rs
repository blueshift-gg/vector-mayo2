//! The MAYO-2 (NIST round 3) verifier for Vector accounts: its address and
//! its lengths.
//!
//! An account is created with the public key, and the verifier adds the key
//! expanded: [`IDENTITY_LEN`] bytes in all, the length that
//! `create_initialize_instructions` takes. A signature is over
//! `"vector:" || message`.
#![cfg_attr(not(feature = "client"), no_std)]

use solana_address::declare_id;
#[cfg(feature = "client")]
use solana_vector_sdk::{signed, SignError, VectorSigner};

#[cfg(feature = "idl")]
codama::codama_program!(name = "vector-mayo2");
declare_id!("mayo2bhketWEHZRAEsRv6WuVfdqWMkkKxJNBbxLnvw1");

/// Length of a public key: what an account is created with.
pub const PUBLIC_KEY_LEN: usize = 2_928;

/// Length of the identity: the public key, then the prepared key.
pub const IDENTITY_LEN: usize = PUBLIC_KEY_LEN + 119_712;

/// Length of a signature.
pub const SIGNATURE_LEN: usize = 239;

/// The signer of a public key, for everything in `solana-vector-sdk`. `sign`
/// signs the bytes it is given.
#[cfg(feature = "client")]
pub fn signer<'a>(
    public_key: &[u8; PUBLIC_KEY_LEN],
    mut sign: impl FnMut(&[u8]) -> Result<[u8; SIGNATURE_LEN], SignError> + 'a,
) -> VectorSigner<'a> {
    VectorSigner {
        identity_len: IDENTITY_LEN,
        ..VectorSigner::new(ID, public_key, move |message| {
            Ok(sign(&signed(message))?.to_vec())
        })
    }
}

/// The instruction, as the IDL has it: `solana_vector_sdk::execute` builds it.
#[allow(dead_code)]
#[cfg_attr(feature = "idl", derive(codama::CodamaInstructions))]
#[repr(u8)]
enum Instruction {
    /// Check that the account's key signed `message`. Vector's `Advance`, later
    /// in the transaction, checks that the message is that transaction.
    #[cfg_attr(
        feature = "idl",
        codama(account(name = "vector", docs = "The vector account, which stores the key")),
        codama(account(
            name = "message",
            docs = "The message, as an address: no account is there"
        ))
    )]
    Verify { signature: [u8; 239] } = 0,
}
const _: () = assert!(size_of::<Instruction>() == 1 + SIGNATURE_LEN);

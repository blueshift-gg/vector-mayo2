# MAYO-2 for Vector

A [Vector](https://github.com/blueshift-gg/vector) account controlled by a [MAYO-2](https://pqmayo.org) key: a post-quantum signature of 239 bytes, from round 3 of NIST's additional signatures. Verified onchain by [`solana-mayo2`](https://github.com/blueshift-gg/solana-mayo2).

> [!WARNING]
> A proof of concept. Unaudited, not deployed, and not yet run on a validator. MAYO is a candidate, not a standard. The program ID is a placeholder.

| | |
|---|---|
| Program ID | `AFfnHqi4QiMkAYgT1dzDNVmETcdyKAZtZFzujjq4K7hx` |
| Identity | the 2,928-byte public key, then 119,712 bytes prepared from it |
| Signature | 239 bytes |
| The key signs | `"vector:" \|\| message` |
| Compute units | 425K, with the `Advance`; about 7.1M once, to register |
| Account | 122,752 bytes, 0.855 SOL of rent |

## Use it

Registering takes 13 `Initialize`s, over at least 6 transactions:

```rust
use solana_vector_mayo2_sdk::{ID as MAYO2, IDENTITY_LEN};

let register = create_initialize_instructions(&payer, &MAYO2, &public_key, IDENTITY_LEN);
```

Then sign as for any verifier:

```rust
let advance = sign_advance_instructions(
    AdvanceSigner::new(&MAYO2, &public_key),
    &nonce,
    |message| *mayo2::sign_with_randomness(&key, &signed(message), &randomness).as_bytes(),
    &[],
    &[passthrough],
    None,
    None,
);
```

`passthrough` is what the account does. Creating an account, and everything else that is the same for every verifier, is in the [Vector Readme](https://github.com/blueshift-gg/vector#use-it). There is no TypeScript signer yet.

## The prepared key

Verifying against the public key expands it first, at about 5.5 million compute units: more than a transaction gets. So it is done once. As Vector creates the account, this program returns the expanded key 1,024 bytes at a time, and Vector stores it after the public key. `Verify` reads it there.

Nobody can store a wrong one. Every byte after the public key is this program's answer, computed onchain from the key the account's address commits to. Anyone can send the `Initialize`s, and the account acts for no one until the last.

## This repository

```text
program/    the verifier: `verify` and `expand` on solana-vector-verifier
sdk/        solana-vector-mayo2-sdk: its address and lengths, which the program uses too
```

```sh
cargo build-sbf --arch v0 --manifest-path program/Cargo.toml
cargo test --workspace
```

The tests run this program with Vector's, through Vector's [test harness](https://github.com/blueshift-gg/vector/tree/master/crates/testing).

## License

[MIT](LICENSE)

# MAYO-2 for Vector

[![mainnet](https://img.shields.io/endpoint?url=https://raw.githubusercontent.com/blueshift-gg/vector-mayo2/badges/mainnet.json)](https://github.com/blueshift-gg/vector-mayo2/actions/workflows/badges.yml)
[![devnet](https://img.shields.io/endpoint?url=https://raw.githubusercontent.com/blueshift-gg/vector-mayo2/badges/devnet.json)](https://github.com/blueshift-gg/vector-mayo2/actions/workflows/badges.yml)
[![audit](https://img.shields.io/endpoint?url=https://raw.githubusercontent.com/blueshift-gg/vector-mayo2/badges/audit.json)](https://github.com/blueshift-gg/vector-mayo2/actions/workflows/badges.yml)
[![formal verification](https://img.shields.io/endpoint?url=https://raw.githubusercontent.com/blueshift-gg/vector-mayo2/badges/formal-verification.json)](https://github.com/blueshift-gg/vector-mayo2/actions/workflows/badges.yml)

A [Vector](https://github.com/blueshift-gg/vector) account controlled by a [MAYO-2](https://pqmayo.org) key: a post-quantum signature of 239 bytes, a candidate in round 3 of NIST's additional signatures and not a standard yet. Verified onchain by [`solana-mayo2`](https://github.com/blueshift-gg/solana-mayo2).

> [!WARNING]
> Unaudited, and not deployed.

| | |
|---|---|
| Program ID | `mayo2bhketWEHZRAEsRv6WuVfdqWMkkKxJNBbxLnvw1` |
| Identity | the 2,928-byte public key, then 119,712 bytes prepared from it |
| Signature | 239 bytes |
| The key signs | `"vector:" \|\| message` |
| Compute units | 429K, with the `Advance`; about 7.1M once, to register |
| Account | 122,752 bytes, 0.855 SOL of rent |

## Use it

```rust
use solana_vector_sdk::{execute, Options};

let mut signer = solana_vector_mayo2_sdk::signer(&public_key, |bytes| {
    Ok(*mayo2::sign_with_randomness(&key, bytes, &randomness).as_bytes())
});
let executed = execute(
    &mut [signer.at(nonce)],
    &fee_payer,
    &instructions,
    &Options { valid_until: Some(slot + 150), ..Options::default() },
)?;
```

In TypeScript there is no package for MAYO-2 yet. A signer is an object, so bring any implementation:

```ts
import { execute, signed, type VectorSigner } from "@blueshift-gg/vector";

const signer: VectorSigner = {
  verifier: new PublicKey("mayo2bhketWEHZRAEsRv6WuVfdqWMkkKxJNBbxLnvw1"),
  identity: publicKey,
  identityLength: 122_640,
  sign: (message) => mayo2.sign(signed(message), secretKey),
};
const { instructions } = await execute({
  signers: [{ signer, nonce }],
  feePayer,
  instructions: actions,
  validUntil: slot + 150,
});
```

`initialize` is 13 instructions here, over 6 transactions. The first is 3,220 bytes, so it needs the V1 format.

`initialize` creates the account, and everything else that is the same for every verifier is in the [Vector Readme](https://github.com/blueshift-gg/vector#use-it).

## The prepared key

Verifying against the public key expands it first, at about 5.5 million compute units: more than a transaction gets. So it is done once. As Vector creates the account, this program returns the expanded key 1,024 bytes at a time, and Vector stores it after the public key. `Verify` reads it there.

Nobody can store a wrong one. Every byte after the public key is this program's answer, computed onchain from the key the account's address commits to. Anyone can send the `Initialize`s, and the account acts for no one until the last.

## This repository

```text
program/    the verifier: `verify` and `expand` on solana-vector-verifier
sdk/        solana-vector-mayo2-sdk: its address, lengths and signer. The program takes its ID from here
idl.json    the IDL, read from the SDK by Codama
```

```sh
cargo build-sbf --arch v0 --manifest-path program/Cargo.toml
cargo test --workspace

# The exact bytes that are deployed, in Docker.
solana-verify build --library-name vector_mayo2
```

The tests run this program with Vector's, through Vector's [test harness](https://github.com/blueshift-gg/vector/tree/master/crates/testing).

## License

[MIT](LICENSE)

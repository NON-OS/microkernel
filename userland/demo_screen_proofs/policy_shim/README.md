# demo_screen_proofs policy_shim

A host stand-in for `nonos_policy_client`, built under that crate name ([`Cargo.toml:26`](Cargo.toml#L26 "nonos_policy_client")). Its user is [`demo_screen_proofs`](../README.md) ([`userland/demo_screen_proofs/Cargo.toml:86`](../Cargo.toml#L86 "demo_screen_proofs_policy_shim")).

There is no policy store on the host, so `lookup` and every `get_*` read answer `None` and the apps show their defaults ([`src/lib.rs:18`](src/lib.rs#L18 "defaults"), [`userland/demo_screen_proofs/policy_shim/src/lib.rs:34`](src/lib.rs#L34 "lookup")). It keeps the field types of `nonos_policy_proto`, so a caller compiles against the real protocol ([`Cargo.toml:30`](Cargo.toml#L30 "nonos_policy_proto")).

| File | Holds |
|---|---|
| [`src/lib.rs`](src/lib.rs) | `lookup`, `get_u8`, `get_bool`, `get_i8`, `get_str`, `call_within` |

## Limits

No policy is ever read, so screens that depend on a stored setting are drawn only in their default state.

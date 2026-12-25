# usercopy_proofs fuzz

cargo-fuzz targets for the user memory copies of [usercopy_proofs](../README.md), over the
host page tables of [`model.rs`](../src/model.rs) ([`Cargo.toml:17`](Cargo.toml#L17 "usercopy_proofs")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`copy_paths`](fuzz_targets/copy_paths.rs#L26 "fuzz_target!(") | Any bytes as a window of user pages (absent, readable, writable, the kernel's alone or a device window) and ranges near it, at the top of user space, in the kernel half or wrapping, through every copy path of `src/usercopy` as it ships ([`check.rs:179`](../src/check.rs#L179 "pub fn paths")): each answer is the one an independent reading of the policy and the page states gives, an accepted copy moves exactly its range, and a refused one moves no byte either way. | nightly ([list](../../../fuzz/targets.json)) |
| [`copy_unmapped`](fuzz_targets/copy_unmapped.rs#L26 "fuzz_target!(") | Any bytes as a copy over a run of user pages, one of which another CPU unmaps at a serve point while it runs ([`check.rs:267`](../src/check.rs#L267 "pub fn unmapped")): no byte reaches the frame after it left, a refused copy has moved a prefix and nothing else, and a reader answers with every byte or none. | nightly ([list](../../../fuzz/targets.json)) |
| [`data_calls`](fuzz_targets/data_calls.rs#L28 "fuzz_target!(") | Any bytes as a window of user pages and the user object calls, MkDataFeed, the crypto calls' vector readers, the artifact copies of MkProcSpawn and the image copy and digest of `src/syscall/microkernel/local_image.rs` on ranges near it ([`data.rs:33`](../src/check/data.rs#L33 "pub fn data_calls")): each answer is the one the call's words, the policy and the page states give, a put or a feed keeps exactly the caller's bytes, a read writes exactly what it answers, and a refused call moves no byte either way. | nightly ([list](../../../fuzz/targets.json)) |
| [`crypto_calls`](fuzz_targets/crypto_calls.rs#L26 "fuzz_target!(") | Any bytes as a window of user pages, a capsule's answer (a reply, a short or long one, a refusal, or the capsule gone) and the crypto calls of `src/syscall/dispatch/crypto` as they ship, the seals and opens with and without AAD, the HMAC, the HKDF and both X25519 calls, with words near the window, misaligned, null, at the top of user space, in the kernel half, wrapping, and lengths at every bound, one past it and past all of them ([`crypto.rs:426`](../src/check/crypto.rs#L426 "pub fn crypto_calls")): each answer is the one an independent reading of the call's checks, the policy, the page states and the capsule gives, a call that answers writes exactly the capsule's bytes where it says, and a refused one writes no byte. Seeded by [`seed.py`](seed.py) with 64 streams of the generator the tests draw from. | nightly ([list](../../../fuzz/targets.json)) |

## Run it

Needs cargo-fuzz and the nightly that [`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins.

```sh
cd userland/usercopy_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run copy_paths
```

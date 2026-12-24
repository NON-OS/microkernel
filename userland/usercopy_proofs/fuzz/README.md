# usercopy_proofs fuzz

cargo-fuzz targets for the user memory copies of [usercopy_proofs](../README.md), over the
host page tables of [`model.rs`](../src/model.rs) ([`Cargo.toml:17`](Cargo.toml#L17 "usercopy_proofs")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`copy_paths`](fuzz_targets/copy_paths.rs#L26 "fuzz_target!(") | Any bytes as a window of user pages (absent, readable, writable, the kernel's alone or a device window) and ranges near it, at the top of user space, in the kernel half or wrapping, through every copy path of `src/usercopy` as it ships ([`check.rs:176`](../src/check.rs#L176 "pub fn paths")): each answer is the one an independent reading of the policy and the page states gives, an accepted copy moves exactly its range, and a refused one moves no byte either way. | nightly ([list](../../../fuzz/targets.json)) |
| [`copy_unmapped`](fuzz_targets/copy_unmapped.rs#L26 "fuzz_target!(") | Any bytes as a copy over a run of user pages, one of which another CPU unmaps at a serve point while it runs ([`check.rs:264`](../src/check.rs#L264 "pub fn unmapped")): no byte reaches the frame after it left, a refused copy has moved a prefix and nothing else, and a reader answers with every byte or none. | nightly ([list](../../../fuzz/targets.json)) |
| [`data_calls`](fuzz_targets/data_calls.rs#L28 "fuzz_target!(") | Any bytes as a window of user pages and the user object calls, MkDataFeed, the crypto calls' vector readers, the artifact copies of MkProcSpawn and the image copy and digest of `src/syscall/microkernel/local_image.rs` on ranges near it ([`data.rs:33`](../src/check/data.rs#L33 "pub fn data_calls")): each answer is the one the call's words, the policy and the page states give, a put or a feed keeps exactly the caller's bytes, a read writes exactly what it answers, and a refused call moves no byte either way. | nightly ([list](../../../fuzz/targets.json)) |

## Run it

Needs cargo-fuzz and the nightly that [`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins.

```sh
cd userland/usercopy_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run copy_paths
```

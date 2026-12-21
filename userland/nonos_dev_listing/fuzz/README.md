# nonos_dev_listing fuzz

cargo-fuzz target for the proposal a Terminal hands the key holder, which
[nonos_dev_listing](../README.md) checks before anything is signed. The crate
links `nonos_dev_listing` ([`Cargo.toml:33`](Cargo.toml#L33 "nonos_dev_listing")),
with `nonos_dev_release_check` to read the sealed result as another machine
does and `nonos_ed25519` to sign it.

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`proposal`](fuzz_targets/proposal.rs#L31 "fuzz_target") | Any bytes are taken or refused, never a panic; the summary shown to the person and the seal take exactly the same proposals and refuse the rest for the same reason; a proposal that is taken, sealed under the key, reads on another machine as a listing of that very app under that key. | nightly ([list](../../../fuzz/targets.json#L908 "proposal")) |

The seed under `corpus/` is the proposal `nonos dev publish` makes for the
Rust template, under the key the target signs with.

## Limits

A run here is the harness of libfuzzer-sys without AddressSanitizer; the
nightly job runs it under cargo-fuzz with it. Each input that is taken is
signed twice with Ed25519, so it runs far fewer inputs a second than a
parser alone: on 2026-12-21, on a 4-core x86_64 container, 723699 inputs
in 241 s, with no failure.

## Run it

```sh
cd userland/nonos_dev_listing/fuzz
cargo fuzz run proposal corpus/proposal
```

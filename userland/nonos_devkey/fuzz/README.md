# nonos_devkey fuzz

cargo-fuzz targets for the bytes [nonos_devkey](../README.md) reads off the
wire: the requests the keyring reads from a Terminal, and the replies a
Terminal reads from the keyring. The crate links `nonos_devkey` alone
([`Cargo.toml:34`](Cargo.toml#L34 "nonos_devkey")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`requests`](fuzz_targets/requests.rs#L33 "fuzz_target") | Any bytes are read whole or refused, never a panic; a DEV_KEY, DEV_PUBLISH, DEV_PUBLISH_DONE, DEV_QUOTE or DEV_QUOTED request that reads is built back by its builder to exactly the bytes it came from. | nightly ([list](../../../fuzz/targets.json#L868 "requests")) |
| [`replies`](fuzz_targets/replies.rs#L36 "fuzz_target") | Under any sequence number, a reply is read whole or refused, never a panic; one that reads is exactly the layout of what it read as, and a refusal is never a positive status. | nightly ([list](../../../fuzz/targets.json#L844
873 "replies")) |

The seeds under `corpus/` are one request of each kind and one reply of
each kind, laid out as the builders write them.

## Limits

A run here is the harness of libfuzzer-sys without AddressSanitizer; the
nightly job runs them under cargo-fuzz with it. On 2026-12-21, on a
4-core x86_64 container, `requests` ran 180641362 inputs and `replies`
207174398, each in 121 s, with no failure; with one assertion turned
round, `requests` failed on its first seeds, so the property is checked.

## Run it

```sh
cd userland/nonos_devkey/fuzz
cargo fuzz run requests corpus/requests
cargo fuzz run replies corpus/replies
```

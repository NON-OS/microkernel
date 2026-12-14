# igb_proofs_libc_shim

The `nonos_libc` that [`igb_proofs`](../README.md) and its fuzz targets link
on the host in place of the real libc, named `nonos_libc` so the mounted igb
driver files resolve their `use` lines unchanged ([`Cargo.toml`](Cargo.toml),
[`src/lib.rs:22`](src/lib.rs#L22 "broker")). No capsule and no image links it.

| Module | What it stands in for |
|---|---|
| [`clock.rs`](src/clock.rs#L23 "Deadline") | deadline and sleep on the host clock; timeouts take as long as on a machine |
| [`entropy.rs`](src/entropy.rs#L24 "AVAILABLE") | the source the station address is drawn from, switchable off |
| [`console.rs`](src/console.rs#L23 "LINES") | the console, every `igb:` line kept per test thread |
| [`broker.rs`](src/broker.rs#L24 "GIVEN_BACK") | grant and claim releases, recorded per thread |
| [`ipc.rs`](src/ipc.rs#L24 "SERVED") | scripted requests for the server loop, replies kept; the loop ends with a `SERVED` panic |
| [`safe_forms.rs`](src/safe_forms.rs#L20 "ipc_reply") | the safe libc forms over these calls |

The shim has no tests of its own.

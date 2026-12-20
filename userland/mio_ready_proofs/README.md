# mio_ready_proofs

Host proofs for the readiness wire of the NONOS selector in the vendored
`mio` (`userland/vendor/mio/src/sys/nonos/ready.rs` and `handle.rs`), mounted
with `#[path]` and read against the doorbell writer and reader of
`capsule_net_sockets`, mounted from its own source. Every doorbell the
service can write is read back exactly by the selector, and nothing else is
read as one ([`Cargo.toml`](Cargo.toml), [`src/lib.rs:19`](src/lib.rs#L19 "path")).
No other crate depends on it; the fuzz target `mio_ready_parse` builds on it.

## What it holds

| Path | Role |
|---|---|
| [`ready`](src/lib.rs#L19 "ready") | the selector half: parse, tokens, waits, the WATCH body, from vendored mio |
| [`userland/mio_ready_proofs/src/lib.rs:34`](src/lib.rs#L34 "handle") | the socket handle a net.sockets reply carries, from vendored mio |
| [`src/watch/mod.rs`](src/watch/mod.rs#L19 "doorbell") | the service half: `doorbell.rs`, `doorbell_read.rs` and the watch table of `capsule_net_sockets` |

## What it proves

| File | Property | Cite |
|---|---|---|
| `ready_tests.rs` | every doorbell the service writes is read back exactly; an ARM reply reads like a doorbell under seq 0 | [ready](src/ready_tests.rs#L33 "every_doorbell_the_service_writes_is_read_back_exactly") |
| `refuse_tests.rs` | nothing short, mistyped or carrying undefined bits is read as a doorbell; the waker break is told apart | [refuse](src/refuse_tests.rs#L24 "what_is_not_a_whole_doorbell_is_not_read_as_one") |
| `wire_tests.rs` | a token names its slot and generation; waits round up to the millisecond; the WATCH body is the layout net.sockets reads | [token](src/wire_tests.rs#L26 "a_token_names_its_slot_and_generation_and_tells_a_reused_slot_apart"), [watch](src/wire_tests.rs#L34 "the_watch_body_is_the_layout_net_sockets_reads"), [wait](src/wire_tests.rs#L44 "a_wait_rounds_up_to_the_millisecond_and_zero_only_looks") |
| `handle_tests.rs` | a reply names a socket only with a whole, nonzero handle; a short body once read as handle 0 (NKA-2026-143) | [handle](src/handle_tests.rs#L31 "a_whole_handle_is_read") |

The fuzz target reads any inbox bytes and holds the selector to the same
answer as the reader of net.sockets, with no panic
([`fuzz/fuzz_targets/mio_ready_parse.rs`](fuzz/fuzz_targets/mio_ready_parse.rs)).

## Run it

```sh
CARGO_TARGET_DIR=/tmp/t cargo test --offline --manifest-path userland/mio_ready_proofs/Cargo.toml
```

Run on 2026-12-14: 9 tests passed, 0 failed.

## Limits

Only the wire is tested: the selector loop, the IPC calls and a running
net.sockets service are not run here.

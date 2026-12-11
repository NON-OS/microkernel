# tide_abi

The Tide engine ABI, version 1: the bytes that pass between the engine
capsule and everything that talks to it (agents, the gate, a verifier on
a host). `abi/engine.toml` pins the layout; this crate is its codec.

## What it is

- A 16-byte frame, then the body of the call, then any token arrays the body
  counts announce.
- Writers fill a caller buffer and readers borrow one: nothing
  allocates, so the crate is `no_std` without `alloc` and builds into the
  capsule, the engine and host tools alike.
- Modules: `frame` (the header), `body` and `message` (each call
  fields), `enums` (the calls, CPU classes, priorities, KV widths),
  `handle`, `digest`, `error` (each refusal a reader can give).

## Where it sits

The engine capsule (`userland/capsule_tide`) reads and writes these frames
on its IPC endpoint; `tide_engine` takes `CpuClass` and the request types
from here; `tide_bench` and the agents speak the same bytes on a host.
The design and the calls are described in
[docs/userland/tide/interfaces.md](../../docs/userland/tide/interfaces.md).

## Build and test

```sh
cd userland/tide_abi && cargo clippy -q --all-targets -- -D warnings
cd userland/tide_abi_proofs && cargo test --release
```

## Proofs

`tide_abi_proofs` reads `abi/engine.toml` and holds the codec to it field
by field and shows each refusal a reader gives (25 tests).

## Limits

Version 1 only; a frame of another version is refused, not translated.

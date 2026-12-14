# hello

`hello` (crate `nonos-example-hello`, binary `hello`) is the smallest program on `nonos_runtime`: it logs one line and returns, and `nonos_main!` exits with 0 ([`main.rs:24`](src/main.rs#L24 "main")). It is an example only: no `Capsule.mk` builds it and no image carries it ([examples index](../README.md)).

The whole program, from [`src/main.rs:22`](src/main.rs#L22 "CAPS"):

```rust
const CAPS: u64 = cap::CAP_CORE_EXEC | cap::CAP_DEBUG;

fn main() {
    let _ = log::log(b"hello from a nonos runtime capsule\n");
}

nonos_main!(CAPS, main);
```

## What it holds

| File | Holds |
|---|---|
| [`src/main.rs`](src/main.rs#L22 "CAPS") | the capability word (CoreExec, Debug) and the entry |

The word is what the program records it needs through `nonos_cap::set_granted`; the kernel enforces the word from the signed manifest ([runtime](../../nonos_runtime/README.md)).

## Run it

It is `no_std` and `no_main` for a NONOS user target. On the host, `cargo build --manifest-path userland/nonos_examples/hello/Cargo.toml` stops at E0152 (a second `panic_impl` lang item beside `std`), checked here on 2026-12-14. It has no tests.

## Limits

- Not signed, enrolled or carried by any image; the boot path `capsule_hello` is a different crate.

# cli

`cli` (crate `nonos-example-cli`, binary `cli_probe`) is a program with no surface: it reads the boot clock and four entropy bytes and logs them as one hex line ([`main.rs:28`](src/main.rs#L28 "main")). It shows the `time_millis`, `entropy` and `log` calls of `nonos_runtime`. It is an example only: no `Capsule.mk` builds it ([examples index](../README.md)).

## What it holds

| File | Holds |
|---|---|
| [`src/main.rs`](src/main.rs#L26 "CAPS") | the capability word (CoreExec, Memory, Debug, Crypto) and the entry |
| [`src/render.rs`](src/render.rs#L20 "render_line") | builds `boot_ms=0x... seed=0x...` in a 96 byte buffer and logs it |
| [`src/hex.rs`](src/hex.rs#L17 "hex_digit") | one nibble to an ASCII hex digit |

## Run it

It is `no_std` and `no_main` for a NONOS user target. On the host, `cargo test --manifest-path userland/nonos_examples/cli/Cargo.toml` stops at E0152 (a second `panic_impl` lang item beside `std`), run here on 2026-12-14. It has no tests.

## Limits

- The results of `entropy` and `log` are ignored; a failed read logs zero bytes.
- Not signed, enrolled or carried by any image.

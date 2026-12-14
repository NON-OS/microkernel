# gui

`gui` (crate `nonos-example-gui`, binary `gui_surface`) creates a 256 by 256 ARGB8888 surface, attaches it, fills it with one colour, marks it damaged and then yields forever ([`main.rs:34`](src/main.rs#L34 "main")). It shows the surface calls of `nonos_runtime`. It is an example only: no `Capsule.mk` builds it ([examples index](../README.md)).

## What it holds

| File | Holds |
|---|---|
| [`src/main.rs`](src/main.rs#L25 "CAPS") | the capability word (CoreExec, Memory and four graphics bits) and the entry |
| [`src/fill.rs`](src/fill.rs#L19 "fill") | writes one ARGB value to every pixel of a mapped surface |

## Run it

It is `no_std` and `no_main` for a NONOS user target. On the host, `cargo test --manifest-path userland/nonos_examples/gui/Cargo.toml` stops at E0152 (a second `panic_impl` lang item beside `std`), run here on 2026-12-14. It has no tests.

## Limits

- A failed `create` or `attach` exits with 1; the result of `damage` is ignored.
- It never exits on its own.
- Not signed, enrolled or carried by any image.

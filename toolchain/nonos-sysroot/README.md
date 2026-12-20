# nonos-sysroot

An empty binary crate whose build compiles `std` for `x86_64-nonos-user` from the `std` of this tree ([`toolchain/nonos-std`](../nonos-std)); the standard library rlibs are kept as the sysroot that `nonos dev build` compiles against on the machine, where there is no `-Zbuild-std` ([`Cargo.toml:1`](Cargo.toml#L1 "x86_64-nonos-user"), [`src/main.rs:17`](src/main.rs#L17 "std")). Its user is the Nix output `nonos-sysroot` ([`tools/nix/default.nix:139`](../../tools/nix/default.nix#L139 "nonos-sysroot")). The design is in [developer builds](../../docs/architecture/developer-builds.md).

## How it works

The Nix build runs `cargo build -Zbuild-std=std,panic_abort` with [`nonos_rt.o`](../nonos-rt/README.md) as a link argument, copies each `std` rlib into `lib/rustlib/x86_64-nonos-user/lib` once, and fails unless exactly one `libstd` is present ([`capsules.nix:103`](../../tools/nix/capsules.nix#L103 "build-std"), [`capsules.nix:119`](../../tools/nix/capsules.nix#L119 "copies")). It copies the target spec and `nonos_rt.o` beside them, because rustc finds a sysroot by the file name of its spec ([`capsules.nix:121`](../../tools/nix/capsules.nix#L121 "spec")). Panics abort ([`Cargo.toml:12`](Cargo.toml#L12 "panic")).

## What it holds

| File | Holds |
|---|---|
| [`src/main.rs`](src/main.rs) | an empty `main`; the crate exists for its build |
| [`Cargo.toml`](Cargo.toml) | the release profile with `panic = "abort"` |

## Run it

```sh
nix build .#nonos-sysroot
```

Not run here on 2026-12-14. A plain `cargo test` builds an empty host binary and runs 0 tests.

## Limits

- The sysroot is usable only by the pinned nightly that built it ([`capsules.nix:93`](../../tools/nix/capsules.nix#L93 "nightly")).
- On-machine compilers are release row A2.2, open: in the tree, not yet gated ([`0.9.4-gates.md:61`](../../docs/release/0.9.4-gates.md#L61 "A2.2")).
- [Developer builds](../../docs/architecture/developer-builds.md) names `tools/nonos_rust_sysroot` as the maker of the on-machine sysroot; this crate is the Nix route to the same rlibs.

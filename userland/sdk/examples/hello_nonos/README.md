# hello_nonos

The smallest graphical application written against the SDK: it names itself, asks for a window and shows it ([`main.rs:23`](src/main.rs#L23 "App")). The package is `hello-nonos` and depends only on [`nonos_sdk`](../../nonos_sdk/Cargo.toml) ([`Cargo.toml:22`](Cargo.toml#L22 "nonos-sdk")); nothing else in the tree depends on it. It declares the base capabilities and the `WINDOW` group and nothing more, through `sdk_main!` ([`main.rs:27`](src/main.rs#L27 "sdk_main")).

[`src/main.rs:22-27`](src/main.rs#L22 "app")
```rust
fn app() {
    let _ = App::new("Hello").window().show();
}

// It opens a window, so it asks for a window. Nothing else.
sdk_main!(app, caps: [WINDOW]);
```

`sdk_main!` places the declared mask in the `.nonos.caps` section and defines `_start` ([`macros.rs:47`](../../nonos_sdk/src/macros.rs#L47 "nonos.caps")). `BASE` is `CoreExec` and `Memory` ([`base.rs:27`](../../nonos_sdk/src/caps/base.rs#L27 "BASE")); `WINDOW` is the four graphics capabilities ([`groups.rs:30`](../../nonos_sdk/src/caps/groups.rs#L30 "WINDOW")).

## What it holds

| File | Role |
|---|---|
| [`main.rs`](src/main.rs#L17 "no_std") | `no_std`, `no_main`, the whole app |

## Run it

It is a `no_std` binary for a NONOS user target, not a host program. `cargo test --manifest-path userland/sdk/examples/hello_nonos/Cargo.toml` fails on the host with a duplicate `panic_impl` lang item (2026-12-14), as expected for such a crate; there are no tests. A capsule build needs the NONOS target and `-Zbuild-std`, as [`nonos_capsule`](../../../platform/nonos_capsule/README.md) runs it.

## Limits

- It has no `Capsule.mk`, so it is not signed, enrolled or carried by any image ([examples index](../README.md)).
- See [the SDK](../../../../docs/userland/sdk/README.md).

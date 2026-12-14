# appkit_demo

A graphical example that paints App Kit widgets, a themed label and a button with rendered text, into a 480 by 320 window and runs it ([`main.rs:34`](src/main.rs#L34 "size")). The package is `nonos-example-appkit`, built on [`nonos_sdk`](../../nonos_sdk/Cargo.toml) and [`nonos_appkit`](../../nonos_appkit/Cargo.toml) ([`Cargo.toml:22`](Cargo.toml#L22 "nonos-appkit")); nothing else in the tree depends on it. It declares the base capabilities and the `WINDOW` group only ([`main.rs:38`](src/main.rs#L38 "WINDOW")).

[`src/main.rs:23-35`](src/main.rs#L23 "app")
```rust
fn app() {
    let theme = Theme::dark();
    let root = Panel::new()
        .label(Label::new(Rect { x: 16, y: 16, w: 300, h: 8 }, "NONOS App Kit", theme.foreground))
        .button(Button::new(
            Rect { x: 16, y: 40, w: 120, h: 28 },
            "Launch",
            theme.button_bg,
            theme.button_fg,
            theme.accent,
        ));
    App::new("App Kit Demo").size(480, 320).background(theme.background).run(root);
}
```

## What it holds

| File | Role |
|---|---|
| [`main.rs`](src/main.rs#L20 "nonos_appkit") | `no_std`, `no_main`, the whole app |

## Run it

It is a `no_std` binary for a NONOS user target. `cargo test --manifest-path userland/sdk/examples/appkit_demo/Cargo.toml` fails on the host with a duplicate `panic_impl` lang item (2026-12-14), as expected for such a crate; there are no tests.

## Limits

- It has no `Capsule.mk`, so it is not signed, enrolled or carried by any image ([examples index](../README.md)).
- The button is drawn, not wired to an action.
- See [the SDK](../../../../docs/userland/sdk/README.md).

# nonos_pinctrl

`nonos_pinctrl` says where the level of a firmware-named GPIO pin is read: given an ACPI `_HID` and a GpioInt pin number, it names the register, or refuses ([`lib.rs:17`](src/lib.rs#L17 "level")). It is pure arithmetic and touches no register; the caller maps the window and reads what it names ([`lib.rs:24`](src/lib.rs#L24 "register")). On the AMD FCH bank the pin number is the pin, one dword each; an Intel pin is refused because no Intel layout derived from a published datasheet exists ([`layouts.rs:18`](src/layouts.rs#L18 "layouts")).

## How it works

[`locate`](src/locate.rs#L32 "locate") picks the controller model from the `_HID` ([`controller`](src/controller.rs#L36 "controller")), then either the AMD pin register ([`amd_pin_reg`](src/amd_regs.rs#L27 "amd_pin_reg")) or, for an Intel layout, the pad by group and community ([`resolve`](src/resolve.rs#L30 "resolve")) and its PADCFG0 offset ([`intel_padcfg0`](src/intel_regs.rs#L44 "intel_padcfg0")). [`LAYOUTS`](src/layouts.rs#L29 "LAYOUTS") is empty: every earlier table was transcribed from another operating system and was dropped (F 46), so Intel drivers poll ([`layouts.rs:24`](src/layouts.rs#L24 "poll")).

## What it holds

| File | Holds |
|---|---|
| [`src/locate.rs`](src/locate.rs#L23 "Line") | the entry point and the `Line` it returns |
| [`src/controller.rs`](src/controller.rs#L22 "Controller") | `_HID` to model; the four AMD ids |
| [`src/amd_regs.rs`](src/amd_regs.rs#L37 "amd_alive") | AMD pin dword and the all-ones check |
| [`src/intel_regs.rs`](src/intel_regs.rs#L32 "intel_pad_stride") | Intel PADBAR, stride by revision, PADCFG0 |
| [`src/group.rs`](src/group.rs#L39 "Layout"), `resolve.rs`, `layouts.rs` | Intel pad layout types and resolution |
| [`src/error.rs`](src/error.rs#L19 "PinError") | `PinError` and `PadError` |

## Run it

```
cargo test --manifest-path userland/pinctrl_proofs/Cargo.toml
```

The crate itself has no tests (0 run here on 2026-12-14); its proofs are [pinctrl_proofs](../pinctrl_proofs/README.md).

## Limits

- Intel pins are always refused until a layout is cited from the PCH datasheet.
- The AMD `_HID` list and register bits are recalled, not read, and marked unverified ([`controller.rs:31`](src/controller.rs#L31 "unverified"), [`lib.rs:26`](src/lib.rs#L26 "unverified")).
- The `Cargo.toml` comment says the i2c drivers link it; no `Cargo.toml` in the tree depends on it except `pinctrl_proofs`.

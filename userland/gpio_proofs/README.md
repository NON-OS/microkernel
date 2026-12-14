# gpio_proofs

Host proofs for [`nonos_gpio`](../nonos_gpio/README.md), the engine of the
x86 GPIO controller driver `capsule_driver_gpio`. The tests drive the real
engine against register models of an AMD bank and an Intel community that
behave as the registers do: status bits cleared by writing one, an interrupt
raised only while enabled, an output driven only where the pad drives
([`Cargo.toml`](Cargo.toml), [`src/lib.rs:20`](src/lib.rs#L20 "amd_io_tests")).
No other crate depends on it.

## What it holds

| File | Role |
|---|---|
| [`src/amd_model.rs`](src/amd_model.rs#L28 "Bank") | an AMD bank: per-pin dwords, write-one-to-clear status, end of interrupt counted |
| [`src/intel_model.rs`](src/intel_model.rs#L25 "PADS") | an Intel community: PADBAR, 16-byte pad stride, group status and enable |
| [`src/intel_pins.rs`](src/intel_pins.rs#L24 "dw0") | reaching the Intel model by firmware pin |
| `src/*_tests.rs` | the tests, one concern per file |

## What it proves

| File | Property | Cite |
|---|---|---|
| `trigger_tests.rs` | every GpioInt flag combination maps to a trigger or is refused | [trigger](src/trigger_tests.rs#L23 "every_flag_combination") |
| `amd_tests.rs` | arming writes trigger, level and enables and never a status bit; a pending pin is cleared alone, then end of interrupt | [amd](src/amd_tests.rs#L29 "arming_each_trigger") |
| `amd_io_tests.rs` | masking holds back delivery; an output is driven only where output enable is set | [amd io](src/amd_io_tests.rs#L28 "masking_levels_and_outputs") |
| `intel_tests.rs` | arming leaves pad mode and routing as firmware set them; a native-function pad, a disabled input and an unplaced pin are refused | [intel](src/intel_tests.rs#L30 "arming_and_refusals") |
| `router_tests.rs` | each pending pin goes to its owner alone; outputs only for the holder of the device | [router](src/router_tests.rs#L29 "each_pin_to_its_owner") |
| `storm_tests.rs` | a storming pin is masked alone and said once; the others are still delivered | [storm](src/storm_tests.rs#L29 "one_pin_masked_the_rest_delivered") |
| `key_tests.rs` | the controller key at the end of a SERIAL record names a broker device or is refused | [key](src/key_tests.rs#L36 "the_key_after_the_strings_names_a_broker_device") |

## Run it

```sh
CARGO_TARGET_DIR=/tmp/t cargo test --offline --manifest-path userland/gpio_proofs/Cargo.toml
```

Run on 2026-12-14: 13 tests passed, 0 failed.

## Limits

The models follow the register behaviour described in the crate, not a
measured part, and no capsule is booted. The
[GPIO and pinctrl page](../../docs/drivers/platform-gpio-and-pinctrl.md)
lists routing a GPIO interrupt as not supported; this crate tests the routing
engine on models only.

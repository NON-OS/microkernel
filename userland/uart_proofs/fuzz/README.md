# uart_proofs fuzz

A cargo-fuzz target for the x86_64 console, `src/arch/x86_64/console.rs`, mounted whole by path
([`console_bytes.rs:69`](fuzz_targets/console_bytes.rs#L69 "#[path")) over a UART whose every
register read comes from the input; see [uart_proofs](../README.md) for the host tests of the same
file.

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`console_bytes`](fuzz_targets/console_bytes.rs#L97 "fuzz_target!(") | The scratch register at the probe and each line-status read after it come from the input, the last byte repeating once it runs out, so a transmitter can stay full for ever and a receiver report data on every read. Nothing panics; no byte costs more than the console's bound of line-status reads ([`console_bytes.rs:131`](fuzz_targets/console_bytes.rs#L131 "line-status reads for one byte")); a byte goes out once, in order, only on a read that showed the transmitter empty ([`console_bytes.rs:141`](fuzz_targets/console_bytes.rs#L141 "written to a full transmitter")), and is dropped only once the bound is spent; the receive buffer is never read, no interrupt is turned on ([`console_bytes.rs:114`](fuzz_targets/console_bytes.rs#L114 "an interrupt on")) and no port outside the UART's eight is touched; with no UART found, no byte touches a port ([`console_bytes.rs:128`](fuzz_targets/console_bytes.rs#L128 "was touched")). | nightly ([list](../../../fuzz/targets.json)) |

## Run it

Needs cargo-fuzz and the nightly that [`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel")
pins:

```
cd userland/uart_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run console_bytes
```

CI names the target in `fuzz/targets.json` as crate `userland/uart_proofs` plus its name;
[`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L91 "does not name") fails when a `[[bin]]`
here is missing from it.

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`, which
`.gitignore` keeps out of the tree.

## Limits

- The console keeps whether the probe found a UART in a static that is never cleared, and libFuzzer
  runs every input in one process: once one input's probe answers, the UART stays found for the
  inputs after it. The target asserts what follows from that, so an input can replay differently
  alone; the host test `console_absent.rs` holds the absent case in a process of its own.
- At most eight bytes are written per input, so a transmitter full for ever costs a run at most
  80,000 reads.
- On a machine with 4 cores, 300 s under cargo-fuzz ran 317,509 inputs without a failure. With the
  probe's answer ignored, the bound raised by one, or a byte written to a full transmitter when the
  bound ran out, it failed within a second each.

# bt_usb_proofs fuzz

cargo-fuzz target for the NBTC control port of the bt_usb driver, in
capsule_driver_bt_usb ([`Cargo.toml:17`](Cargo.toml#L17 "NBTC"),
[`nbtc.rs:34`](fuzz_targets/nbtc.rs#L34 "nbtc/mod.rs")); see [bt_usb_proofs](../README.md).
The target mounts the driver's `nbtc/` and the `Answer` of `link/desk.rs` by
path, as the proofs crate does, so it fuzzes the code the capsule runs.

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`nbtc`](fuzz_targets/nbtc.rs#L77 "assert") | Any run of requests, framed or not, from Settings, the shell or anyone else (each told apart by its pid through the driver's own `caller`), between link events drawn by [`nbtc_model.rs`](fuzz_targets/nbtc_model.rs#L36 "event"): no panic; each reply is one frame of at most `REPLY_MAX` octets whose length, op, flags and request id match the request; a busy reply is the status alone; only Settings changes the board, the shell reads health, link and battery only, and anyone else is refused; the bond and battery lists count what they carry, and a battery level names only a place that holds a bond. | nightly ([list](../../../fuzz/targets.json)) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/bt_usb_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run nbtc
```

CI names each target in `fuzz/targets.json` as crate `userland/bt_usb_proofs` plus the target
name; [`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L91 "does not name") fails when a
`[[bin]]` here is missing from it. The nightly
[`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron") runs the `ci` entries through
[`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"), 30 minutes each unless an entry
sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L108 "minutes"), under the slug
`userland-bt_usb_proofs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`, which
`.gitignore` keeps out of the tree (line 2, `corpus/`).

## Limits

- Not run under cargo-fuzz for this page. On 2026-12-22 a plain build, with no
  coverage instrumentation, ran 36,964,127 inputs in 121 s without a failure: a
  smoke run, not a fuzzing campaign. The same build, with the shell let start
  pairing, failed within a minute. A target checks only what its assertions name.
- The link side is a model: it writes the board as the capsule's `Env` may, but
  not in the orders only a real link reaches. HID input and pairing itself are
  covered by the host tests, not here.

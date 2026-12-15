# nonos_qjs fuzz

cargo-fuzz targets for QuickJS-ng, the C JavaScript engine the browser runs page scripts in, built
by [nonos_qjs](../README.md) with AddressSanitizer and libFuzzer coverage
([`Cargo.toml:18`](Cargo.toml#L18 "QuickJS-ng"), [`Cargo.toml:33`](Cargo.toml#L33 "hosted")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`js_eval`](fuzz_targets/js_eval.rs#L46 "fuzz_target") | Any script in a fresh engine with the heap and stack limits of the browser and a shorter time budget: the engine returns from every script, an answer or an exception, never a fault the sanitizer sees. | nightly ([list](../../../fuzz/targets.json#L331 "js_eval")) |
| [`dom_eval`](fuzz_targets/dom_eval.rs#L60 "assert") | Any script with the C DOM bindings over a real tree, the host answering as the browser does (-1 for no node, ids that may be stale): no fault, under the same limits as `js_eval`. | nightly ([list](../../../fuzz/targets.json#L459 "dom_eval")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/nonos_qjs/fuzz
cargo +nightly-2026-01-16 fuzz run js_eval -- -dict=js.dict
```

CI names each target in `fuzz/targets.json` as crate `userland/nonos_qjs` plus the target name;
[`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L71 "does not name") fails when a `[[bin]]`
here is missing from it. The nightly [`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron")
runs the `ci` entries through [`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"),
30 minutes each unless an entry sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L82 "minutes"),
under the slug `userland-nonos_qjs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`.
`js.dict` is a libFuzzer dictionary of script tokens, passed with `-dict`
([`Cargo.toml:20`](Cargo.toml#L20 "dict")). `dom_tree.rs`, `dom_host_read.rs` and `dom_host_edit.rs`
are modules of `dom_eval`, not targets.

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.

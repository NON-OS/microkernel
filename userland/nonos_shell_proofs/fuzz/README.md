# nonos_shell_proofs fuzz

cargo-fuzz targets for the line editor and terminal shell of nonos_shell, driven through the kit of
[nonos_shell_proofs](../README.md) ([`Cargo.toml:28`](Cargo.toml#L28 "nonos_shell"),
[`Cargo.toml:29`](Cargo.toml#L29 "nonos_shell_proofs")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`edit_decode`](fuzz_targets/edit_decode.rs#L41 "assert") | The decoder never panics, gives the same keys however the bytes are cut, and holds a paste to `MAX_PASTE`. | nightly ([list](../../../fuzz/targets.json#L17 "edit_decode")) |
| [`edit_keys`](fuzz_targets/edit_keys.rs#L82 "assert") | Any keys, time, resizes and attach events: no stray terminal bytes, the line valid UTF-8 within `MAX_BUF`, the cursor on screen. | nightly ([list](../../../fuzz/targets.json#L21 "edit_keys")) |
| [`edit_paste`](fuzz_targets/edit_paste.rs#L38 "assert") | A paste goes into the line as text, cut to its bound, never runs without Enter, and draws no byte a terminal acts on. | nightly ([list](../../../fuzz/targets.json#L25 "edit_paste")) |
| [`edit_line`](fuzz_targets/edit_line.rs#L38 "assert") | Lexer, colouring, completion and joining: tokens and colours inside the text, a completion span ending at the cursor, a join keeping every byte but line ends. | nightly ([list](../../../fuzz/targets.json#L29 "edit_line")) |
| [`term_keys`](fuzz_targets/term_keys.rs#L70 "assert") | The shell behind nsh.front: nothing after `Exit`, each recorded command one line, and nothing drawn but the escapes of the editor. | nightly ([list](../../../fuzz/targets.json#L33 "term_keys")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/nonos_shell_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run edit_decode
```

CI names each target in `fuzz/targets.json` as crate `userland/nonos_shell_proofs` plus the target
name; [`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L71 "does not name") fails when a
`[[bin]]` here is missing from it. The nightly
[`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron") runs the `ci` entries through
[`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"), 30 minutes each unless an entry
sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L82 "minutes"), under the slug
`userland-nonos_shell_proofs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`, which
`.gitignore` keeps out of the tree (line 2, `corpus/`).

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.

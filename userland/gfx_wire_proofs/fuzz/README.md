# gfx_wire_proofs fuzz

cargo-fuzz targets for NVGP, the wire between the compositor and a display driver, compiled from
nonos_gfx_wire by [gfx_wire_proofs](../README.md), and for the request bodies a client sends the
compositor ([`Cargo.toml:17`](Cargo.toml#L17 "NVGP"),
[`Cargo.toml:36`](Cargo.toml#L36 "gfx_wire_proofs"),
[`Cargo.toml:35`](Cargo.toml#L35 "compositor_proofs"),
[`Cargo.toml:37`](Cargo.toml#L37 "nonos_modes")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`gfx_request`](fuzz_targets/gfx_request.rs#L37 "assert") | NVGP framing: none panics; a request decodes to exactly the payload its header declares, never past 256 bytes or the frame, and its header encodes back to its bytes; a reply is held to its request; an output notice gives only a reason it names. | nightly ([list](../../../fuzz/targets.json#L294 "gfx_request")) |
| [`gfx_body`](fuzz_targets/gfx_body.rs#L45 "assert") | Every NVGP body: none panics; a decoded body encodes and decodes back to itself; a flush or mode list holds no more entries than carried or allowed; a cursor is at most 64 a side with its hot spot inside; the resize rule never asks for the size already shown. | nightly ([list](../../../fuzz/targets.json#L298 "gfx_body")) |
| [`compositor_requests`](fuzz_targets/compositor_requests.rs#L41 "assert") | Each client request body of the compositor: OP_LAYER_CONTENT is taken only at its own length with a layer named, never its own content, and its words held as sent; scene submit and damage are clipped to the canvas; every other request is read without a panic. | nightly ([list](../../../fuzz/targets.json#L302 "compositor_requests")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/gfx_wire_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run gfx_request
```

CI names each target in `fuzz/targets.json` as crate `userland/gfx_wire_proofs` plus the target
name; [`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L71 "does not name") fails when a
`[[bin]]` here is missing from it. The nightly
[`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron") runs the `ci` entries through
[`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"), 30 minutes each unless an entry
sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L82 "minutes"), under the slug
`userland-gfx_wire_proofs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`, which
`.gitignore` keeps out of the tree (line 2, `corpus/`).

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.

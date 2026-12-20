# stark-attest: verifying and the numbers

This page shows how to verify a trailer yourself and where each published number comes from.

## Verify it yourself, right now

The verifier compiles of this crate to WebAssembly. `verifier-wasm/` builds
`verify_attestation_trailer`, the v3 check the NONOS kernel ran at spawn before
it moved to `nox_verify`, into 94 KB of wasm, and
`web/` is a dependency-free page that loads a real enrolled kernel trailer
and root, verifies the STARK in your tab in about 100 ms, and lets you flip
one bit of the proof to watch it get refused. Nothing leaves your machine.

```
cargo build --release --target wasm32-unknown-unknown -p stark-attest-verifier-wasm
node web/smoke.mjs        # headless: verifies the fixture, then refuses a tampered one
```

In the NONOS tree, no workflow builds or tests this crate on push. Only
`ci-release-artifacts.yml` builds the wasm verifier, for a release. The CI
these pages mention is the crate, from before it was folded in.
`userland/stark_proofs` tests the engine through `nix flake check`.

## The numbers, and where they come from

Every figure this repository publishes is produced by CI on a public runner
and committed into `bench/` as JSON with raw samples, host, commit, and the
compiled parameters. The canonical records are in the repo; the discipline
behind them, including the audit that once caught this repository
benchmark reporting elided work, is [docs/methodology.md](methodology.md).

From the current records, on the CI runner:

| operation | measured |
|---|---|
| verify one member | 8.9 ms |
| reject a tampered trailer | 8.9 ms |
| prove one member | 1.2 s |
| enroll 64 MiB of artifacts, bytes through the sponge | 21.95 s |
| enroll 64 MiB of artifacts, hybrid measurement | 16.7 ms |

The last two rows are the same security statement for this deployment,
because the proof context already binds the BLAKE3 digest of each artifact; the
hybrid removes redundant work rather than adding an assumption. The docs say
precisely when that reasoning does not transfer to other systems:
[docs/membership.md](membership.md).

Soundness is published under both models, side by side, in
`bench/soundness.json`: the provable unique-decoding floor and the
list-decoding regime the deployed literature analyses under. Reporting only
one of them would be advocacy.

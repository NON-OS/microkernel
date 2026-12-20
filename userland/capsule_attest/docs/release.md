# capsule_attest: files, the wire format, state, build and verification

The files of `capsule_attest`, its wire format, the state it keeps, how it is built into the image, and its checks; part of [capsule_attest](../README.md).

## Files

| Concern | File |
|---|---|
| Entry and heap init | `main.rs` |
| Wire protocol | `protocol/*.rs` |
| Invariant table and probes | `state/invariants/` |
| Product identity | `state/product.rs` |
| Process table read and sender identity | `state/live/` |
| Server loop | `server/runner.rs` |
| Reply builder | `server/respond.rs` |
| Router | `server/handlers/router.rs` |
| Per-op handlers | `server/handlers/{health,proof_summary,proof_invariants,proof_verdict,proof_boot,proof_capsule_list,route_report,proof_route}.rs` |

## Wire format

A 20-byte header (magic `0x41545354`, `'ATST'`, version 1), then the typed
payload. Replies carry a status word after the header. Per-op payload layouts
are in the handler files.

## State

The invariant table and the product identity are compile-time tables. The
capsule list and the verdicts come from a fresh process table read per query.
The route board holds the latest report from each transport, in memory only.
Nothing is written to a file.

## Build and image

`nonos-capsule-attest` is in `microkernel-desktop-offline`, so every desktop
image carries it, and in the two input end-to-end profiles. Init spawns it
with the desktop services, and the supervisor restarts it if it ends. The
kernel mirror is `src/userspace/capsule_attest/`. The certificate, manifest
and v4 trailer are committed under `nonos-data/trust/capsules/attest.*`.

## Checks

`userland/route_proof_proofs` runs the route report, board and authorization
code, and `userland/service_header_proofs` the request header decode. No
booted run of this capsule is recorded yet.

# nsh_wire_proofs fuzz

cargo-fuzz targets for the parsers of nsh_wire, each reading network bytes before anything is known
about the sender ([`Cargo.toml:17`](Cargo.toml#L17 "nsh_wire"),
[`Cargo.toml:36`](Cargo.toml#L36 "nsh_wire")); see [nsh_wire_proofs](../README.md).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`nsh_frame`](fuzz_targets/nsh_frame.rs#L41 "assert") | At every stage a length taken is within the cap of the stage, and a split frame is one the stage admits. | not fuzzed in CI ([list](../../../fuzz/targets.json#L1533 "nsh_frame")) |
| [`nsh_hello`](fuzz_targets/nsh_hello.rs#L28 "assert") | A parsed hello is exactly its length and encodes back to the same bytes. | not fuzzed in CI ([list](../../../fuzz/targets.json#L1541 "nsh_hello")) |
| [`nsh_host_proof`](fuzz_targets/nsh_host_proof.rs#L29 "assert") | `HOST_PROOF` signs all but its signature, holds whole registry entries and a well-formed host. | not fuzzed in CI ([list](../../../fuzz/targets.json#L1545 "nsh_host_proof")) |
| [`nsh_user_auth`](fuzz_targets/nsh_user_auth.rs#L30 "assert") | `USER_AUTH` and `ESCALATE` sign all but their signature; the grant inside obeys every grant rule. | not fuzzed in CI ([list](../../../fuzz/targets.json#L1557 "nsh_user_auth")) |
| [`nsh_grant`](fuzz_targets/nsh_grant.rs#L29 "assert") | A parsed grant obeys every rule, and the bytes its issuer signed are a prefix of it. | not fuzzed in CI ([list](../../../fuzz/targets.json#L1537 "nsh_grant")) |
| [`nsh_enrol`](fuzz_targets/nsh_enrol.rs#L30 "assert") | An enrolment names a well-formed host and fleet, is within `MAX_ENROL`, and signs at most eight boot application digests, none zero or repeated. | not fuzzed in CI ([list](../../../fuzz/targets.json#L1529 "nsh_enrol")) |
| [`nsh_record`](fuzz_targets/nsh_record.rs#L31 "assert") | Entries numbered from 0 without a gap, times never going back, a footer that agrees. | not fuzzed in CI ([list](../../../fuzz/targets.json#L1549 "nsh_record")) |
| [`nsh_session`](fuzz_targets/nsh_session.rs#L31 "assert") | Each session body that parses encodes back to the same bytes where an encoder exists. | not fuzzed in CI ([list](../../../fuzz/targets.json#L1553 "nsh_session")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/nsh_wire_proofs/fuzz
python3 seed.py --out corpus
cargo +nightly-2026-01-16 fuzz run nsh_frame
```

CI names each target in `fuzz/targets.json` as crate `userland/nsh_wire_proofs` plus the target
name; [`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L71 "does not name") fails when a
`[[bin]]` here is missing from it. The nightly
[`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron") runs the `ci` entries through
[`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"), 30 minutes each unless an entry
sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L82 "minutes"), under the slug
`userland-nsh_wire_proofs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

[`seed.py`](seed.py#L17 "Seed") writes one valid body of each kind into `corpus/<target>/` under
`--out` (default `corpus`). No target is seeded in CI. `rules.rs` in `fuzz_targets/` is a module,
not a target. The corpus stays out of the tree (`.gitignore` line 2, `corpus/`).

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
- Not fuzzed in CI: `nsh_frame`, `nsh_hello`, `nsh_host_proof`, `nsh_user_auth`, `nsh_grant`,
  `nsh_enrol`, `nsh_record`, `nsh_session`. These run only by hand.

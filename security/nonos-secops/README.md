# nonos-secops

The library and two binaries behind the attestation security tools: `nonos-defend` checks an attested image before it is flashed, and `nonos-attack` mounts a battery of attacks and a parser fuzz against the same check ([`Cargo.toml:20`](Cargo.toml#L20 "nonos-defend")). Every check is the path half of the boot gate, the shared `nonos-attest-path` verify over the boot-side byte layout, so a verdict here is the verdict at boot ([`src/lib.rs:19`](src/lib.rs#L19 "nonos-attest-path")). The threat model and tool usage are in [the security README](../README.md); the gate is described in [STARK attestation](../../docs/security/stark-attestation.md).

## How it works

- `kernel_context` is the BLAKE3 hash of the kernel bytes followed by the boot epoch, big-endian, as the bootloader builds it ([`src/attest/context.rs:23`](src/attest/context.rs#L23 "kernel_context")).
- `enroll_kernel` places the kernel in slot 0 of a padded Poseidon tree of depth 8 and returns the root and trailer; on failure it returns a zero root and an empty trailer, which every gate refuses ([`src/attest/enroll.rs:27`](src/attest/enroll.rs#L27 "enroll_kernel"), [`src/attest/constants.rs:21`](src/attest/constants.rs#L21 "DEPTH")).
- `verify_kernel_attestation` calls `nonos_attest_path::verify` with `Kind::Kernel` ([`src/attest/verify.rs:24`](src/attest/verify.rs#L24 "verify_kernel_attestation")).
- `parse_image_footer` returns `None` for any out-of-range offset rather than indexing past the buffer ([`src/attest/image.rs:17`](src/attest/image.rs#L17 "footer")).
- `trailer_parser_is_total` runs the gate under `catch_unwind`; a panic is a boot-time denial of service ([`src/attest/parser.rs:25`](src/attest/parser.rs#L25 "trailer_parser_is_total")).

## The battery

An attack passes only when the gate refuses it; the baseline must verify, or the refusals would be vacuous ([`src/offense/battery.rs:19`](src/offense/battery.rs#L19 "refused"), [`src/offense/battery.rs:37`](src/offense/battery.rs#L37 "vacuous")).

| Id | Category | Attack |
|---|---|---|
| `BASELINE` | sanity | the genuine image verifies |
| `KRN-TAMPER` | integrity | flip a kernel byte, keep the trailer ([`battery.rs:46`](src/offense/battery.rs#L46 "KRN-TAMPER")) |
| `KRN-TRUNC` | integrity | drop a byte from the image |
| `KRN-SWAP` | impersonation | foreign kernel under a stolen trailer ([`battery.rs:74`](src/offense/battery.rs#L74 "KRN-SWAP")) |
| `KRN-FORGE` | forgery | trailer under a different root |
| `TRL-FLIP` | forgery | flip a bit inside the path trailer ([`battery.rs:103`](src/offense/battery.rs#L103 "TRL-FLIP")) |
| `IMG-RUNT` | malformed | undersized image refused, not a panic |
| `KRN-EMPTY` | impersonation | empty kernel on a real trailer ([`battery.rs:124`](src/offense/battery.rs#L124 "KRN-EMPTY")) |

The fuzzer feeds random bytes and mutations of a real trailer from a seeded xorshift64, so a failing input is replayable ([`src/offense/fuzz.rs:28`](src/offense/fuzz.rs#L28 "fuzz"), [`src/rng.rs:17`](src/rng.rs#L17 "xorshift64")).

## What it holds

| Path | Holds |
|---|---|
| [`src/attest/`](src/attest/mod.rs) | constants, context, enroll, image assembly and parse, verify, parser oracle |
| [`src/offense/`](src/offense/mod.rs) | battery, `Finding` and `Severity`, fuzzer |
| [`src/rng.rs`](src/rng.rs) | deterministic PRNG |
| [`src/bin/defend.rs`](src/bin/defend.rs) | `nonos-defend <attested-image> <kernel-attest-root.bin>` |
| [`src/bin/attack.rs`](src/bin/attack.rs) | `nonos-attack battery [--json]`, `nonos-attack fuzz [iterations]` |

## Run it

```sh
bash security/tests/run.sh 50000
nix build .#checks.x86_64-linux.attest-battery
```

The script runs the battery, checks that the JSON report says `"held":true`, then fuzzes ([`run.sh:16`](../tests/run.sh#L16 "nonos-attack")). Nix runs it as `attest-battery` ([`tools/nix/checks.nix:213`](../../tools/nix/checks.nix#L213 "attest-battery")). The crate holds no `#[test]` functions. Not run here on 2026-12-14: the offline registry lacks `clap`, which `embed-trailer` needs.

## Limits

- The STARK half of the gate (`nox_verify`) is not linked; this crate checks the path half only ([`../README.md:7`](../README.md#L7 "nox_verify")).
- `PAD_SEED` serves the battery trees only; a release tree takes its pad seed from the enroll tool ([`src/attest/constants.rs:25`](src/attest/constants.rs#L25 "battery")).
- Capsule attestation is not attacked here; the battery covers the kernel self-attestation only ([`src/offense/battery.rs:24`](src/offense/battery.rs#L24 "kernel")).
- The doc comment of `nonos-defend` and the package description still say STARK, while the code checks a Poseidon path ([`src/bin/defend.rs:18`](src/bin/defend.rs#L18 "STARK")).

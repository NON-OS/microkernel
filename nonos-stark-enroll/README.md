# nonos-stark-enroll

The enrolment tool builds attestation trees and writes their trailers. Capsule
membership uses a slot-bound native path. Release kernel and bootloader
membership requires a v4 trailer with a Merkle path and a STARK proof under
the enrolled root. See the [attestation format](../docs/security/stark-attestation.md).

## Verbs

| verb | what it does |
|---|---|
| `capsules <root.bin> <CAPS:image:trailer-out> ...` | one 256-slot tree over every capsule given, each with its capability word |
| `kernel <image> <root.bin> <trailer.bin>` | a one-slot tree over the BLAKE3 of the kernel |
| `bootloader <image.efi> <root.bin> <trailer.bin>` | a one-slot tree over the PE Authenticode SHA-256 of the loader |
| `apple-stage1 <stage.elf> <stage.bin> <root.bin> <trailer.bin>` | the same over the measurement the Apple first stage takes of itself (`nonos-boot-measure/src/apple_stage.rs`) |
| `kernel-native <image> <root.bin> <trailer.bin>` | a native kernel path for development |
| `bootloader-native <image.efi> <root.bin> <trailer.bin>` | a native loader path for development |
| `verify`, `verify-kernel`, `verify-bootloader` | re-check written trailers with the gates' own check |
| `verify-exact` | verify trailers and require the transcript to list exactly the shipped capsules |
| `recompute <root.bin.transcript>` | rebuild a root from its transcript alone and compare |
| `refusal-variants <root.bin> <CAPS:image:trailer> <outdir>` | broken trailers for the test-only refusal profile |
| `authenticode <image.efi>` | print the digest the firmware would log for a loader |
| `selftest` | the enroll, trailer and gate loop end to end, with spliced and flipped proofs refused |

The two native boot verbs require `NONOS_ENROLL_PATHS=1`. Their v3
transcripts identify the native leaf rule. Use `--allow-dev` when checking
them with the independent verifier.

The tool derives the pad seed from the enrolment inputs with
`derive::pad_seed`. It rechecks each trailer before writing the root, path
and transcript. The transcript records the epochs, depth, seed and slots so
an independent reader can rebuild the root.

`authenticode` and `bootloader` refuse a loader whose digest changes when
padded to 8 bytes, since signing pads the image and the firmware would then
log a value that was never enrolled.

## Proving

The slots are proven on worker threads: `NONOS_JOBS` (or `NONOS_ENROLL_JOBS`)
when set, else every core but one, never more than `NONOS_PROOF_MEM_MB`
(three quarters of the memory by default) holds at 512 MiB a proof
(`src/stark/budget.rs`). A format 8 proof of one kernel slot measured 193 ms
with a peak of 6,720 KiB, and its trailer verified in 28 ms (one slot on a
4-core x86_64 host, 10 December 2026; the tool prints both figures per proof).
Capsule slots are native paths and prove nothing: 170 slots enrolled in
0.07 s and verified in 0.04 s on the same host. Each finished proof prints one
`progress:` line on stderr with the count, the slot, the time spent and an
estimate of the time left.

The prover `stark_proofs` (with `fri8` and `parallel`) and the verifier
`nox_verify` come from STARKs main. The commit is the flake `starks` input,
which `tools/nonos-starks-sync` writes into `Cargo.lock`.

## Build and use

From this directory, `cargo build --release`. The flake builds it as part of
`.#host-tools`. `make` calls it for `ZK_CAPSULE_ROOT`, the kernel enrollment
stamp and the loader; the seal (`nix run .#seal`) calls `capsules`, `kernel`
and `bootloader` in that order. The roots it writes are committed under
`nonos-data/trust/policy/`, the capsule trailers under
`nonos-data/trust/capsules/`.

## What it does not do

- Its cargo tests cover the exact-set comparison only; `selftest` is its check.
- The epochs in every context are fixed at 1.
- It signs nothing. The release records over the roots are made by
  `tools/nonos-policy-approve` with the device policy key.

# Attestation proofs: commands, output and exit status

This page covers the commands of `nonos-proof-verify`, what a pass and a failure print, and the exit codes.

## Commands

| Command | The gate it repeats | Measurement |
|---|---|---|
| `capsule --root R --image ELF --caps HEX TRAILER...` | the capsule spawn gate | BLAKE3 of the ELF, the capability word granted, policy epoch 1 |
| `kernel --root R --image IMAGE TRAILER...` | the loader check of the kernel | BLAKE3 of the image, boot epoch 1 |
| `bootloader --root R --image EFI TRAILER...` | the kernel check of its loader | the PE Authenticode SHA-256 the firmware logs, boot epoch 1 |
| `transcript FILE [--root R] TRAILER...` | the same checks, slot by slot | taken from the transcript; no image needed |

`transcript` reads a `nonos-policy-transcript v2` file (the `.transcript` the
enroll tool writes beside every root). It rebuilds the root from the slots and
the pad seed, refuses a transcript whose slots do not give the root it
records, then checks each trailer against the slot its path opens. With
`--root`, the transcript must be for that root.

To check every capsule trailer committed in the tree against the release
capsule policy root:

```sh
nonos-proof-verify transcript \
  nonos-data/trust/policy/zk_capsule_policy_root.bin.transcript \
  nonos-data/trust/capsules/*.zk_trailer.bin
```

## What a pass and a failure print

```text
nonos-proof-verify 1.0.0
root a3189f36...b1a8  the release capsule policy root (nonos-data/trust/policy/zk_capsule_policy_root.bin)
transcript ...zk_capsule_policy_root.bin.transcript: 115 slots, root reproduced
VERIFIED      capsule slot 30  nonos-data/trust/capsules/about.zk_trailer.bin  (native path)
...
verdict: VERIFIED, 115 of 115, release root, release trailers
```

For any root other than the three committed in `nonos-data/trust/policy`, the
root line reads `development root, not a release`, and so does the verdict.
A refusal names the stage and a stable code:

```text
FAILED        capsule slot 0  a.trailer  path: the path does not fold to the root for this measurement [302]
verdict: FAILED, 1 of 1 refused
```

| Code | Stage | Meaning |
|---|---|---|
| 300 | parse | not a v4 trailer of this kind |
| 301 | development | a path-only trailer, and `--allow-dev` was not given |
| 302 | path | the path does not fold to the root for this measurement |
| 303 | root | the root is not four canonical field words |
| 304 | publics | the statement has no public words for this kind |
| 305, 306 | slot | (transcript) the slot is padding, or of another kind |
| 401 to 407 | stark | `nox_verify` refused the proof (400 plus its refusal code) |

`--allow-dev` accepts a development image trailers (the path alone, no
STARK). Each is reported as `path only ... never a release`, and the report is
those of never a release.

## Exit status

| Code | Verdict | When |
|---|---|---|
| 0 | `verified` | every trailer passed |
| 1 | `failed` | a trailer, or the transcript, was refused |
| 2 | `could-not-check` | a file could not be read, an image could not be measured, a root is not 32 canonical bytes, or the command line was wrong |

A run that could not check something never exits 0 and never prints
`VERIFIED`, even when its other trailers passed. A refusal outranks it: one
refused trailer makes the run `failed`.

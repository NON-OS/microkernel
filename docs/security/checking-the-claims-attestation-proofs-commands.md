# Attestation proofs: commands, output and exit status

This page covers the commands of `nonos-proof-verify`, what a pass and a failure print, and the exit codes.

## Commands

| Command | The gate it repeats | Measurement |
|---|---|---|
| `capsule --root R --image ELF --caps HEX TRAILER...` | the capsule spawn gate | BLAKE3 of the ELF, the capability word granted, policy epoch 1 ([measure](../../nonos-proof-verify/src/run/image.rs#L41 "Capsule"), [epoch](../../nonos-proof-verify/src/measure.rs#L22 "POLICY_EPOCH")) |
| `kernel --root R --image IMAGE TRAILER...` | the loader check of the kernel | BLAKE3 of the image, boot epoch 1 ([measure](../../nonos-proof-verify/src/run/image.rs#L42 "Kernel"), [epoch](../../nonos-proof-verify/src/measure.rs#L24 "BOOT_EPOCH")) |
| `bootloader --root R --image EFI TRAILER...` | the kernel check of its loader | the PE Authenticode SHA-256 the firmware logs, boot epoch 1 ([`authenticode_of`](../../nonos-proof-verify/src/measure.rs#L73 "authenticode_of")) |
| `transcript FILE [--root R] TRAILER...` | the same checks, slot by slot | taken from the transcript; no image needed ([`in_slot`](../../nonos-proof-verify/src/run/slots.rs#L71 "in_slot")) |
| `device [--boot-root R] [--kernel-root R] [--nonce HEX] ENTRY...` | the check of an NZKDPRF1 device proof | none here: the roots and context come from the entry, and any root or nonce given must match it ([`decode_device`](../../nonos-proof-verify/src/device.rs#L56 "decode_device")) |
| `boot FILE [--image IMAGE] [--root R]` | the gate of the kernel or loader slot the file names | the statement words of an NBEX1 file against its root and measurement; `--image` measures the `kernel.bin` or loader here ([`measure`](../../nonos-proof-verify/src/boot.rs#L59 "measure")); the facts the file carries are printed as stated by the machine, not proven ([text](../../nonos-proof-verify/src/boot.rs#L178 "not proven")) |

`transcript` reads a `nonos-policy-transcript v2` file (the `.transcript` the
enroll tool writes beside every root,
[`HEADER`](../../nonos-proof-verify/src/transcript.rs#L30 "HEADER")). It rebuilds the root from the slots
and the pad seed, refuses a transcript whose slots do not give the root it
records ([`read`](../../nonos-proof-verify/src/transcript.rs#L89-L96 "root")), then checks each trailer
against the slot its path opens ([`in_slot`](../../nonos-proof-verify/src/run/slots.rs#L71 "in_slot")).
With `--root`, the transcript must be for that root
([refusal](../../nonos-proof-verify/src/run/slots.rs#L49-L55 "given")).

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
root line reads `development root, not a release`, and so does the verdict
([`RELEASE`](../../nonos-proof-verify/src/roots.rs#L31 "RELEASE"),
[root line](../../nonos-proof-verify/src/report.rs#L157 "development")). A refusal names the stage and a
stable code ([`stage`](../../nonos-proof-verify/src/refused.rs#L44 "stage"),
[`code`](../../nonos-proof-verify/src/refused.rs#L55-L65 "code")):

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
| 305, 306 | slot | (transcript) the slot is padding, or of another kind ([305](../../nonos-proof-verify/src/run/slots.rs#L88 "code"), [306](../../nonos-proof-verify/src/run/slots.rs#L98 "code")) |
| 401 to 407 | stark | `nox_verify` refused the proof (400 plus its refusal code, [`Stark`](../../nonos-proof-verify/src/refused.rs#L62 "Stark")) |
| 480 to 482 | stark | a Format 8 proof refused: the words, the encoding, then the engine ([`eight`](../../nonos-proof-verify/src/refused.rs#L86-L92 "eight")) |

`--allow-dev` accepts a development image trailers (the path alone, no
STARK). Each is reported as `path only ... never a release`, and the report is
those of never a release ([path-only line](../../nonos-proof-verify/src/report.rs#L247 "VERIFIED"),
[`check_v4`](../../nonos-proof-verify/src/check.rs#L82-L112 "check_v4")).

## Exit status

The codes are those of [`exit_code`](../../nonos-proof-verify/src/report.rs#L47-L53 "exit_code").

| Code | Verdict | When |
|---|---|---|
| 0 | `verified` | every trailer passed |
| 1 | `failed` | a trailer, or the transcript, was refused |
| 2 | `could-not-check` | a file could not be read, an image could not be measured, a root is not 32 canonical bytes ([`read_root`](../../nonos-proof-verify/src/run.rs#L60-L65 "read_root")), or the command line was wrong |

A run that could not check something never exits 0 and never prints
`VERIFIED`, even when its other trailers passed. A refusal outranks it: one
refused trailer makes the run `failed`
([`verdict`](../../nonos-proof-verify/src/report.rs#L127-L138 "verdict")).

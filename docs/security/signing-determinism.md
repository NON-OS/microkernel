# Deterministic signing and enrollment

Part of [Boot chain and signatures](boot-chain-and-signatures.md).

Every ML-DSA-65 signature the signer makes, on a release entry, a capsule
manifest or a NONOS ID certificate, uses the deterministic mode of
[FIPS 204](https://csrc.nist.gov/pubs/fips/204/final): the per-signature
random value is fixed at zero, so one key and one message always give the same
signature. Every P-256 signature the device policy key makes takes the
deterministic nonce of [RFC 6979](https://www.rfc-editor.org/rfc/rfc6979).
This page says why, what it costs, and what is still random. On-device
signing (wallet, nsh client, enrollment) stays hedged; determinism applies to
the build-host signer only.

## One function

`MlDsa65::sign` is the only ML-DSA-65 signing function
([`nonos-sign/src/algs/mldsa65/sign.rs:36`](../../nonos-sign/src/algs/mldsa65/sign.rs#L36 "sign")). It reaches the C signer through
`guard::signature`, which always switches on the zero mode, under the lock
that keeps it from ever reaching a key pair
([`nonos-sign/src/algs/mldsa65/guard.rs:62-71`](../../nonos-sign/src/algs/mldsa65/guard.rs#L62-L71 "signature")). The manifest and certificate
tools sign through `sign_with` ([`nonos-sign/src/sign/dispatch.rs:23`](../../nonos-sign/src/sign/dispatch.rs#L23 "sign_with")), and
`sign-release` calls `MlDsa65::sign` directly
(`nonos-sign/src/cli/sign_release.rs:55`), so release and manifest
signatures cannot take different modes.

## Why

The seal signs the manifest of every capsule. With the hedged mode each seal drew
fresh randomness, so two seals of the same inputs with the same keys gave
different manifests, a different kernel, and a different image. With the
deterministic mode a sealed image is a function of its inputs and keys,
except for the enrollment draws below, and a rebuilt image can be compared
byte for byte.

## What it costs

The hedged mode adds randomness so that a fault injected into the signer, or
a side channel measured on it, is harder to turn into the secret key. That
matters on an exposed signing device: a smart card or a phone. NONOS signs
manifests and releases on a build host that holds its keys, not on a device
an attacker can glitch or probe while it signs, so that protection buys
little here. The security of the scheme against forgery does not depend on the
mode, and a deterministic signature verifies with the same verifier.

## The draws of the enrollment, derived

The enrollment drew its policy tree pad seed and each STARK proof 64
bytes of blinding from the system, so two seals of the same inputs gave two
roots and two sets of trailers, and the kernel that embeds them differed.
Both are now derived (`nonos-stark-enroll/src/derive.rs`): keyed BLAKE3, a
PRF under a dedicated 32-byte enroll key, over everything each value
depends on, each use under its own domain tag:

| Value | Tag | Over |
|---|---|---|
| pad seed | `nonos/enroll/pad_seed/v1` | every slot kind and context, in slot order |
| blinding | `nonos/enroll/blind/v1` | the prover format and point, the policy root, the slot kind, context and path, the attempt and the half |

The tag of the format, `format7` (`format`, `nonos-stark-enroll/src/stark/prove.rs`), changes whenever the attestation prover wire or transcript changes, as well as its point.

Every part is length-prefixed, so no two lists of parts hash alike. One
commit, one key set and one input list then give one root, one set of
trailers and one image.

Zero knowledge needs the blinding unpredictable to anyone who sees the
proof. A PRF output under a key they do not hold is that, as long as the
key stays secret and is used for nothing else. The pad seed was public
before and stays public: the transcript of the root records it, so an auditor
can rebuild the root.

Zero knowledge holds with keyed-deterministic blinding
up to the PRF advantage while the enroll key stays secret; equal inputs give
identical proofs, revealing only their equality; compromise of the key is
retroactive. Whoever holds the key can recompute every blinding made under
it, so a leaked key exposes every witness ever proven under it, and is
replaced with every enrollment made again. Rotating the key changes every
trailer and no root: the pad seed is public in the transcript, and the key
gives it reproducibility for key holders, not secrecy. A proof length
varies with its blinding, so a build pins trailer bytes or hashes, never a
length.

The key is `.keys/enroll_key.bin` beside the signing keys, or the file
`NONOS_ENROLL_KEY` names, exactly 32 bytes. A development build uses a
development key (`nonos-ci/setup-signing-key.sh` writes one); a release
uses the release enroll key, which the release signer holds. The file is
preferred:
`NONOS_ENROLL_KEY` names a path, never the key, and is not set in CI. A
missing key, a key of another length, an all-zero key, or a key file group
or others can read (any mode but 600 or 400) stops enrollment;
it never falls back to the draws of the system. `.keys/` is git-ignored, and the
seal refuses to stage anything under it (`tools/nonos_seal/keys.py`).

## P-256 approvals, RFC 6979

The device policy key signs `boot_root.approval`, which the kernel holds
the loader to, `kernel.approval`, under which the TPM releases the device
secret, and the rollback floor. Each is ECDSA P-256 over a digest the TPM
checks as given, so it is signed prehashed. With a drawn nonce, two seals of
one loader root gave two `boot_root.approval` files, and the ESP that
carries one differed with it. All three now sign through one function,
`sign_prehashed` (`tools/nonos_policy/p256.py`), which takes the RFC 6979
nonce, derived by HMAC-SHA256 from the key and the digest, checks the
signature against the public key before returning it, and returns r and s
as 32 bytes each. `boot-root`, `approve` and `sign-floor` in
`tools/nonos-policy-approve` all call it. One key and one digest give one
signature; the verifier is unchanged. The nonce stays secret to anyone
without the key, which is what ECDSA needs of it, and a repeated nonce only
ever comes from a repeated digest, which gives the same signature again.

## The seal side

`tools/nonos_seal` hands the enroll key to every `nonos-stark-enroll` it
runs, by absolute path in `NONOS_ENROLL_KEY`, so a step run from another
directory reads the same key (`enrollment`, `tools/nonos_seal/keys.py`).
Without the key a development seal stops and names
`nonos-ci/setup-signing-key.sh`; a release seal stops as for any other
release key. The scratch trust bootstrap makes a 32-byte key once and keeps
it on every later run (`nonos-ci/scratch-trust-bootstrap.sh`), so a dev copy
sealed twice enrolls alike. It is a secret with no public half, so the key
manifest, which fingerprints public halves, leaves it out.

## What is still random

Key generation draws from the system, as it must, and refuses a failed draw.
The enroll key and every signing key are therefore made once and kept: a key
made again changes every root and signature made with it, which
`tools/nonos-image-twice` names when it happens between its two builds.

## How it is tested

`scripts/check_sign_host_only.py`, a step of `nonos-ci/local-checks.sh`, walks the path
dependencies of the kernel, the loader and every capsule, and fails, naming
the chain, if nonos-sign is in any of them: the deterministic signer is never
linked into code that runs on a NONOS machine.

`a_manifest_signs_to_the_same_bytes_twice_by_either_path_and_verifies` signs
one manifest twice through the trait and once through the dispatch: all
three are the same bytes, they verify under both verifiers, and another body
neither verifies nor signs the same
([`nonos-sign/src/algs/mldsa65/tests.rs:56`](../../nonos-sign/src/algs/mldsa65/tests.rs#L56 "a_manifest_signs_to_the_same_bytes_twice_by_either_path_and_verifies")). The neighbouring tests check that
a failed system draw refuses a key but never touches a signature, and that the
zero mode never reaches a key pair while both run at once.

`nonos-stark-enroll selftest` holds the derivation: the PRF repeats, and
another key, another tag or another split of the parts each give another
output; one key and one input list enroll to the same root and trailers
twice; each of the three attempts of the prover and another format get their
own blinding; and proofs of one slot under two keys differ and both verify
(`nonos-stark-enroll/src/selftest_derive.rs`).

`tools/nonos_release_tests/test_p256.py` holds the P-256 side: one key and
one digest give one (r, s), which verifies; another digest or another key
gives another; and `boot_root.sign` gives the same record twice.

## See also

- [Boot chain and signatures](boot-chain-and-signatures.md)
- [Reproducible builds](../build/reproducible-builds.md)

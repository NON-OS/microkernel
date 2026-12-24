# Deterministic signing: derived enrollment draws, P-256 and the seal

This page covers how the random draws of an enrollment are derived, the RFC 6979 nonces of the P-256 approvals, and the seal side.

## The draws of the enrollment, derived

The enrollment drew its policy tree pad seed and each STARK proof 64
bytes of blinding from the system, so two seals of the same inputs gave two
roots and two sets of trailers, and the kernel that embeds them differed.
Both are now derived: keyed BLAKE3
([`prf`](../../nonos-stark-enroll/src/derive.rs#L46-L53 "prf")), a PRF under a dedicated 32-byte enroll key
([`EnrollKey`](../../nonos-stark-enroll/src/derive.rs#L35 "EnrollKey")), over everything each value
depends on, each use under its own domain tag:

| Value | Tag | Over |
|---|---|---|
| pad seed | [`nonos/enroll/pad_seed/v1`](../../nonos-stark-enroll/src/derive.rs#L29 "PAD_TAG") | every slot kind and context, in slot order ([`pad_seed`](../../nonos-stark-enroll/src/derive.rs#L119-L123 "pad_seed")) |
| blinding | [`nonos/enroll/blind/v1`](../../nonos-stark-enroll/src/derive.rs#L30 "BLIND_TAG") | the prover format and point, the policy root, the slot kind, context and path, the attempt and the half ([`blinding`](../../nonos-stark-enroll/src/derive.rs#L59-L73 "blinding")) |

The tag of the format, `format8`
([`format`](../../nonos-stark-enroll/src/stark/prove.rs#L53-L55 "format")), changes whenever the attestation prover wire or transcript changes, as well as its point.

Every part is length-prefixed, so no two lists of parts hash alike
([length prefix](../../nonos-stark-enroll/src/derive.rs#L49 "update")). One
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

The key is `.keys/enroll_key.bin` beside the signing keys
([`DEFAULT_PATH`](../../nonos-stark-enroll/src/derive.rs#L33 "DEFAULT_PATH")), or the file `NONOS_ENROLL_KEY` names,
exactly 32 bytes ([`key`](../../nonos-stark-enroll/src/derive.rs#L79-L92 "key")). A development build uses a
development key ([`nonos-ci/setup-signing-key.sh:48`](../../nonos-ci/setup-signing-key.sh#L48 "place") writes one); a release
uses the release enroll key, which the release signer holds. The file is
preferred:
`NONOS_ENROLL_KEY` names a path, never the key, and is not set in CI. A
missing key, a key of another length, an all-zero key
([`key`](../../nonos-stark-enroll/src/derive.rs#L84-L91 "Ok")), or a key file that grants group or others any
permission bit ([`refuse_shared`](../../nonos-stark-enroll/src/derive.rs#L100-L106 "refuse_shared")) stops
enrollment; it never falls back to the system draws. `.keys/` is git-ignored
([`.gitignore`](../../.gitignore#L47 "keys")), and the seal refuses to stage
anything under it ([`tools/nonos_seal/keys.py:58-60`](../../tools/nonos_seal/keys.py#L58-L60 "private")).

## P-256 approvals, RFC 6979

The device policy key signs `boot_root.approval`, which the kernel holds
the loader to, `kernel.approval`, under which the TPM releases the device
secret, and the rollback floor. Each is ECDSA P-256 over a digest the TPM
checks as given, so it is signed prehashed. With a drawn nonce, two seals of
one loader root gave two `boot_root.approval` files, and the ESP that
carries one differed with it. All three now sign through one function,
[`sign_prehashed`](../../tools/nonos_policy/p256.py#L24 "sign_prehashed"), which takes the RFC 6979
nonce, derived by HMAC-SHA256 from the key and the digest, checks the
signature against the public key before returning it
([`verify`](../../tools/nonos_policy/p256.py#L31 "verify")), and returns r and s
as 32 bytes each ([return](../../tools/nonos_policy/p256.py#L33 "to_bytes")). `boot-root`
([`sign_prehashed`](../../tools/nonos_policy/boot_root.py#L49 "sign_prehashed")), `approve`
([`approve`](../../tools/nonos-policy-approve#L154 "sign_prehashed")) and `sign-floor`
([`sign_floor`](../../tools/nonos_policy/cli.py#L62-L66 "sign_floor")) in
`tools/nonos-policy-approve` all call it
([wiring](../../tools/nonos-policy-approve#L187-L188 "boot_root_cli")). One key and one digest give one
signature; the verifier is unchanged. The nonce stays secret to anyone
without the key, which is what ECDSA needs of it, and a repeated nonce only
ever comes from a repeated digest, which gives the same signature again.

## The seal side

`tools/nonos_seal` hands the enroll key to every `nonos-stark-enroll` it
runs, by absolute path in `NONOS_ENROLL_KEY`, so a step run from another
directory reads the same key
([`enrollment`](../../tools/nonos_seal/keys.py#L61-L69 "enrollment")).
Without the key a development seal stops and names
`nonos-ci/setup-signing-key.sh`; a release seal stops as for any other
release key. The scratch trust bootstrap makes a 32-byte key once and keeps
it on every later run
([bootstrap](../../nonos-ci/scratch-trust-bootstrap.sh#L86 "enroll_key")), so a dev copy
sealed twice enrolls alike. It is a secret with no public half, so the key
manifest, which fingerprints public halves, leaves it out.

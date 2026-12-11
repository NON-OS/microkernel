# Deterministic ML-DSA-65 signing

Part of [Boot chain and signatures](boot-chain-and-signatures.md).

Every ML-DSA-65 signature the signer makes, on a release entry, a capsule
manifest or a NONOS ID certificate, uses the deterministic mode of
[FIPS 204](https://csrc.nist.gov/pubs/fips/204/final): the per-signature
random value is fixed at zero, so one key and one message always give the same
signature. This page says why, what it costs, and what is still random.

## One function

`MlDsa65::sign` is the only ML-DSA-65 signing function
(`nonos-sign/src/algs/mldsa65/sign.rs:36`). It reaches the C signer through
`guard::signature`, which always switches on the zero mode, under the lock
that keeps it from ever reaching a key pair
(`nonos-sign/src/algs/mldsa65/guard.rs:62-71`). The manifest and certificate
tools sign through `sign_with` (`nonos-sign/src/sign/dispatch.rs:26`), and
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

## What is still random

The enrollment. Its draws are per machine by design, and they are the one
part of a sealed image that is not reproducible
([Reproducible builds](../build/reproducible-builds.md#a-development-image-built-twice)).
Key generation draws from the system, as it must, and refuses a failed draw.

## How it is tested

`a_manifest_signs_to_the_same_bytes_twice_by_either_path_and_verifies` signs
one manifest twice through the trait and once through the dispatch: all
three are the same bytes, they verify under both verifiers, and another body
neither verifies nor signs the same
(`nonos-sign/src/algs/mldsa65/tests.rs:56`). The neighbouring tests check that
a failed system draw refuses a key but never touches a signature, and that the
zero mode never reaches a key pair while both run at once.

## See also

- [Boot chain and signatures](boot-chain-and-signatures.md)
- [Reproducible builds](../build/reproducible-builds.md)

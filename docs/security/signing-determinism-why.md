# Deterministic signing: one function, why, and the cost

This page covers the one ML-DSA-65 signing function the signer uses, why it signs deterministically, and what that costs.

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

The seal signs every capsule manifest. With the hedged mode each seal drew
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

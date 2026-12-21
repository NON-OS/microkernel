# Deterministic signing and enrollment

Part of [Boot chain and signatures](boot-chain-and-signatures.md).

Every ML-DSA-65 signature the signer makes, on a release entry, a capsule
manifest or a NONOS ID certificate, uses the deterministic mode of
[FIPS 204](https://csrc.nist.gov/pubs/fips/204/final): the per-signature
random value is fixed at zero, so one key and one message always give the same
signature ([`sign`](../../nonos-sign/src/algs/mldsa65/sign.rs#L36 "sign"),
[zero draw](../../nonos-sign/src/algs/mldsa65/host_randombytes.c#L55-L57 "nonos_deterministic_random")). Every P-256 signature the device policy key makes takes the
deterministic nonce of [RFC 6979](https://www.rfc-editor.org/rfc/rfc6979)
([`sign_prehashed`](../../tools/nonos_policy/p256.py#L29 "deterministic_signing")).
This page says why, what it costs, and what is still random. On-device
signing (wallet, nsh client, enrollment) stays hedged; determinism applies to
the build-host signer only.

## Parts

- [One function, why, and what it costs](signing-determinism-why.md)
- [The derived enrollment draws, P-256 approvals and the seal side](signing-determinism-derivation.md)
- [What is still random, and how it is tested](signing-determinism-testing.md)

## See also

- [Boot chain and signatures](boot-chain-and-signatures.md)
- [Reproducible builds](../build/reproducible-builds.md)

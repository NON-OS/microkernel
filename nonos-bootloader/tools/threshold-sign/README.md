# NØNOS threshold signing

FROST threshold signatures on the Edwards25519 curve. Multiple parties collaborate to produce a single 64-byte Schnorr signature under one group public key.

Status: a standalone tool. Nothing in the bootloader or the kernel checks its signatures, and its key generation uses a trusted dealer. The host tools of the bootloader are described in [the bootloader page](../../../docs/security/boot-chain-and-signatures.md).

---

## Why threshold signatures

Traditional multi-sig requires collecting multiple separate signatures and verifying each one. If you need 3-of-5 approval, you store and verify 3 signatures.

Threshold signatures are different. The 3-of-5 parties collaborate through a two-round protocol to produce a single 64-byte signature. Anyone verifying it sees one signature and one public key. That signature could only have been created if at least 3 of the 5 keyholders participated.

During signing no party holds the full private key. During setup one party does: `threshold-keygen` draws every polynomial coefficient in one process from one RNG, so whoever runs it holds the secret until the shares are handed out and that process ends.

---

## How it works

**Key generation** splits a secret into n shares with threshold t. Each participant gets one share. The shares are constructed so that any t of them can reconstruct the signing capability, but t-1 shares reveal nothing.

**Signing** happens in two rounds:
1. Each participant generates a random commitment and shares it
2. After seeing all commitments, each participant produces a signature share
3. Any t signature shares combine into the final signature

The pieces are Shamir secret sharing, Schnorr signatures and Lagrange interpolation.

---

## The tools

```
threshold-keygen          Generate t-of-n key shares (one-time setup)
threshold-round1          Generate signing commitment (each participant)
threshold-create-package  Bundle message + commitments (coordinator)
threshold-round2          Generate signature share (each participant)
threshold-aggregate       Combine shares into final signature
threshold-verify          Verify a signature
threshold-sign            All-in-one for testing (not for production)
```

---

## Build

```
cargo build --release
```

The tool is its own Cargo workspace; run that from this directory.

```
```

---

## Parts

- [Distributed signing, step by step, and testing locally](docs/signing.md)
- [Security and file formats](docs/security.md)

---

## Bootloader integration

None yet. The kernel check of the loader takes one Ed25519 and one ML-DSA-65 signature from `sign-kernel`. `KeystoreV2` in the loader has a `verify_multisig` function, but nothing calls it, and it does not read FROST signatures.

---

## References

- FROST paper: https://eprint.iacr.org/2020/852
- Ristretto: https://ristretto.group/
- Ed25519: RFC 8032

---

## License

AGPL-3.0

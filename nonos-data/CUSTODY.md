# NØNOS trust keystore: custody and production ceremony

This repository is the NØNOS trust keystore. It holds only **public** trust
material: the trust-anchor public key and policy, each capsule publisher public
keys, signed identity certificates, signed manifests, the transparent capsule
attestation root and commitments, and the per-capsule attestation trailers.

It never holds a secret. Every private seed: the trust anchor seed, the
per-capsule publisher seeds, and the ZK enrollment/nonce seeds: lives outside
this repository and is git-ignored at the source tree (`.keys/`, `*.secret`,
`device_secrets.txt`). A verifier only ever needs the public material here plus
the baked anchor to check the whole chain; it never needs a secret. That is why
CI can verify the chain without holding any custody.

## What signs what

```text
trust anchor (ed25519 + ML-DSA-65 seed, offline)
    signs -> per-capsule NØNOS-ID certificate  (embeds the capsule publisher pubs)
per-capsule publisher key (ed25519 + ML-DSA-65 seed, offline)
    signs -> capsule manifest  (binds the ELF payload hash + capability mask + endpoints)
ZK capsule enrollment secret (offline)
    enrolls -> transparent capsule attestation root  (committed)
    proves  -> per-capsule zk_trailer  (committed; proves membership without revealing the secret)
```

The anchor and publisher signatures are hybrid: a classical Ed25519 signature and
a post-quantum ML-DSA-65 signature, both required. The attestation layer is a
transparent (no trusted setup) enrolled-secret proof.

## Custody classes

| Secret | Where it lives | Rotation impact |
|---|---|---|
| Trust anchor seed | offline signer only; pub baked into the bootloader | re-issues every capsule certificate; new anchor pub must be re-baked |
| Per-capsule publisher seed | offline signer only; pub committed here | re-signs that capsule cert + manifest |
| ZK capsule enrollment seed | offline signer only; never committed | re-enrolls the attestation root; re-attests every trailer |
| ZK boot enrollment seed | offline signer only; never committed | re-enrolls the boot identity root |

## Parts

- [The production ceremony, rotation, and the assurance note](CUSTODY-ceremony.md)

# stark-attest: machine-checked facts, the problem and interoperability

This page covers which facts are machine-checked, the problem the crate solves, and its verified interoperability.

## What is machine-checked

`lean/` holds a Lean 4 development, core library only, no `sorry`, with CI
printing the axiom dependencies of every advertised theorem and failing on
anything beyond the two core axioms. It covers the security seams as well as the
algorithms: the trailer parse is total (no input reads out of bounds), no
admissible artifact can occupy a reserved padding slot even against a broken
hash, the soundness parameters of the verifier are its own whatever a proof
claims, and the fast Goldilocks reduction agrees with the plain modulus on
all inputs. What the proofs are about, and what they are not, is stated in
[lean/README.md](../lean/README.md); the model-versus-code gap is real and one
consequence of it is documented honestly in the changelog.

The parameters of the in-circuit Poseidon are derived, not tabulated: round
constants from BLAKE3 of a public domain string, a Cauchy diffusion matrix
that is MDS by theorem. A binary re-derives all of them independently and CI
fails if the compiled crate disagrees: [docs/poseidon-spec.md](poseidon-spec.md).

## What problem this solves

Release signing tells you who published a set of bytes. It does not give you
a single small statement that a whole set of artifacts is exactly what it
claims, verifiable per-member without fetching or trusting anything else.
Projects hack around this with detached signature lists, SHA256SUMS files
signed as a blob, or transparency logs that need an online service. A
`stark-attest` root is 32 bytes you can print in a release note, carve into a
bootloader, or pin in a client; each artifact then carries its own proof of
membership under it, offline, with a verifier small enough to embed anywhere,
including a web page.

The proofs bind three things at once, and all three are checked in one
verification: the measurement of the artifact, a context the issuer chooses (in
NONOS it is the capability mask a capsule was granted), and an epoch (so
the set of the yesterday cannot answer for those of today). A swapped artifact, a tampered
context, and a replayed epoch all fail the same gate. Ten adversarial forgery
classes are exercised in CI on every push, and all of them are refused.

## Verified interoperability

This held while `nonos-stark-enroll` wrote v3 trailers with this crate. It
no longer does: the enroll tool now writes v4 trailers (`NATTV4`), proven with
`stark_proofs` from NON-OS/STARKs and checked with `nox_verify`, and this CLI
does not read them. The example below is the v3 interoperability as it was.
An in-crate round-trip test also pins the builder and the canonical
verifier to one wire format, a guard that exists because the two once
disagreed and nothing noticed until the gate was compiled for a second
consumer. That story is in the changelog, deliberately.

```
nonos-stark-enroll capsules root.bin 0x19:a.bin:a.zk 0x1819:b.bin:b.zk
# nonos binds context = caps as 8 big-endian bytes, then epoch as 8
stark-attest verify root.bin \
    00000000000000190000000000000001:a.bin:a.zk \
    00000000000018190000000000000001:b.bin:b.zk
# => ok a.bin, ok b.bin, verified 2 proofs
```

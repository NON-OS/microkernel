# Verification architecture: limits and findings

Part of [the verification architecture](ARCHITECTURE.md): the edges of what
the verification establishes, and the defects and preconditions it turned up.

## What is not claimed

The verification is broad but bounded, and it is worth being exact about the
edges.

The cryptographic primitives are proved functionally correct against their
standards, and their comparison logic constant time by construction. No timing
side-channel analysis such as dudect is run, and no static constant-time
verifier such as ct-verif. A residual timing leak in code not marked constant
time would not be caught here.

Memory safety and the stated security invariants are proved on the surfaces
listed above. Full functional correctness of the whole kernel is not proved. That
is a different and far larger undertaking, a fully verified kernel, and it is not what
this stack sets out to do.

The post-quantum signature path (ML-DSA-65) is a C library reached through an
FFI shim. It cannot be host-included as Rust and so is not covered by these
crates. It requires a bootloader-side FFI harness, which is future work.

The Kani and Verus and Lean proofs are checked by their respective tools, pinned
to specific versions in CI. The runnable proofs are checked by `cargo test`.
None of these tools proves the absence of a defect outside the property it
checks.

Two Lean modules state their own limits explicitly. The STARK field module
proves the ring laws of modular arithmetic for every modulus; the existence
of multiplicative inverses depends on the Goldilocks modulus being prime and
is checked on the real field code by its known-answer tests, not stated
abstractly. The Merkle binding theorem is conditional on injectivity of the
compression function: collision resistance of BLAKE3 remains an assumption
here exactly as it is everywhere else in this document.

## Findings

The fuzz targets beside the kernel ZK verifier hold two properties its proofs
need. The PLONK verifier `ct_is_all_zero` returns one for an all-zero input
and zero otherwise, so `1 - ct_is_all_zero(commitment)` never underflows. The
range verifier refuses a zero-bit proof, in which the structure checks would
pass vacuously and no bit proof would be examined.

The NVMe identify parsers read fixed offsets with no length check on their
byte-slice argument. The only caller passes a fixed 4096-byte DMA slice; the
public function does not enforce that precondition and panics on a short
slice.

# Discussion and future directions

The architecture generalizes beyond the properties currently proven. Three
directions extend it, each strengthening a different part of the proof-to-code
link.

**Widening the mechanically-extracted set.** Every function in the trusted path
is a candidate for Layer 2c. The obstacle is not the proof but the extraction
setup: a function is extractable once its module dependencies are mirrored so the
compiler can lower it, and the remaining work is mechanical. As the extracted set
grows, the hand-written Lean models for those functions become redundant and can
be retired in favor of the extracted definitions, monotonically shrinking the
transcription surface. The functions with the shallowest dependencies, the pure
validators and allocators, are the natural next targets.

**Binding the corpus to the boot attestation.** The proof-corpus root of
Definition 16 is a commitment to exactly what is proven. Feeding it as a public
input of the boot attestation of the kernel would make the boot proof state two facts:
that the image is the enrolled one, and that it is the image whose properties were
machine-checked, checkable by anyone who rebuilds the repository and recomputes
the root. This is an engineering binding across the enrollment tool, the
kernel-side verifier, and the build, proven by a boot rather than a theorem, and
it is honest about its claim: it commits the running image to its proof corpus,
it does not arithmetize the Lean checker.

**Closing the compiler gap.** The extraction reasons over the MIR of the compiler,
which removes the human transcription step but still trusts the lowering from MIR
to machine code. A verified backend in the mold of CompCert, or a translation
validator over the emitted code, would close the remaining gap, at which point the
chain from theorem to instruction would be mechanically checked end to end for the
extracted functions. This is the same frontier the verified L4 kernel C-refinement and CompCert
address, approached from the Rust side.

# Conclusion

NØNOS demonstrates that a substantial, memory-safe systems kernel can carry
machine-checked security proofs whose link to the running code is not left as an
act of faith. Runnable proofs execute the real source, Verus reasons over the
real bit-operations, and mechanical extraction lowers the MIR of the compiler into
Lean for direct proof, so a spectrum of techniques covers the trusted path,
ordered by the tightness of their link to the executable. The corpus is large,
887 admissible theorems across 120 modules, audited to the axiom with 168 flagship
closures and zero `sorry`, reproducible from a clean checkout, and inventoried in
a continuously checked manifest, and a transparent post-quantum attestation gate
enforces the proven admission discipline at runtime. The scope is narrower than
total functional correctness and is stated as such throughout. Within that scope,
every claim in this document is machine-checked over the code that runs, and the
architecture that makes this possible, a memory-safe language, a narrow trusted
path, and proofs ordered by their fidelity to the executable, is the contribution
this work makes to the design of verified systems.

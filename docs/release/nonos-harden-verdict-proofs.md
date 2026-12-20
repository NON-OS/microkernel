# nonos-harden: how it is proved

This page covers the proofs of the crate: fixtures, the GO cases, one flipped byte, the attacks of the adversarial review, fuzzing and mutants.

## How it is proved

Run the proofs with `cargo test --manifest-path nonos-harden/Cargo.toml`.
They are in the test lanes of the tree.

- **Fixtures.** The proofs build a sealed release with the code the seal itself runs.
  `sign-kernel` makes the signature block and footer, and `embed-trailer`
  assembles the attested kernel, inside a real git tree that has its own
  keys.
- **GO cases.** That development release reads
  `GO (development image, not a release), 1 declared limit` and exits 5. The
  release profile reads `GO, 1 declared limit` and exits 0.
- **One flipped byte.** The `tools/nonos-flip-byte` in the tree itself flips one byte
  in a copy of the release, and the copy reads NO-GO:
  - A byte flipped in the image names `release.sealed`.
  - A byte flipped in the kernel names both `release.sealed` and
    `release.kernel-signature`.
- **The attacks of the adversarial review.** Each attack from the review is a
  proof, and each now fails as it should:
  - an unsigned kernel on the ESP;
  - kernel bytes changed after the record was written;
  - other kernel keys in a release tree;
  - a tree planted inside the release;
  - a file git ignores;
  - a rename into the trust set;
  - a skip-worktree flag;
  - a clean filter;
  - a changed executable bit;
  - a link in place of a tracked file;
  - a link planted beside the verdict;
  - a FIFO, a link or an oversized file where a file is read;
  - a grandchild process past the time limit.
- **Fuzzing (proptest).** Every parser of untrusted input gets arbitrary
  bytes and also mutated or cut copies of the genuine documents. The parsers
  covered are the record, the receipt, the ledger, the kernel image, the
  verifier report, the matrix summary, the key file, and the declared-limits
  list.
  - No parser panics.
  - A mutated record that is still accepted names only safe paths and
    well-formed digests.
  - No mutation of the kernel is accepted as another kernel or another
    rollback index.
  - Every cut of the kernel is refused.
- **Mutants.** Each line of `nonos-harden/mutants.json` breaks one rule and
  names the proof that catches it. `python3 nonos-harden/mutants.py` applies
  each mutant to a copy of the crate and checks that its proof fails. The crate
  itself is never changed. A separate proof checks that every mutant still
  applies exactly once.

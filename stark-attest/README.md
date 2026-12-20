# stark-attest

Attest a set of artifacts with one 32-byte statement, transparently, and
post-quantum. Then verify it anywhere, including in a browser tab.

`stark-attest` commits a set of files (a release, a firmware image and its
components, a package registry snapshot, the userland of an operating system) to a
single Merkle root, and issues each member a self-contained trailer: a STARK
membership proof binding the measurement of that member, a caller-chosen context,
and an epoch, under that root. Anyone holding the root can verify any member
in milliseconds. There is no trusted setup, no ceremony, and no toxic waste;
the construction rests on hashing (Poseidon over the Goldilocks field, FRI
for low-degree testing), which is also why it is post-quantum by construction
rather than by patch.

The engine is the `nonos-stark` crate the NONOS operating system built its
first gates on. The gates on NONOS main
have since moved to v4 trailers and the `nox_verify` verifier from
NON-OS/STARKs; this crate checks the v3 trailers. The crate is also
the engine of the zkolang shielded-transfer stack, and the two deployments
develop it against the test corpora of each other, which has repeatedly caught
defects neither could see alone. The prover and the verifier read their
soundness parameters from one module (`attest_params.rs`), so a drift between
the two is a compile error, not a quiet downgrade.

## Parts

- [Verify it yourself, and the numbers and where they come from](docs/verify-and-numbers.md)
- [What is machine-checked, what problem this solves, and verified interoperability](docs/scope-and-interop.md)
- [The repository map, and status and honesty](docs/map-and-status.md)

## License

AGPL-3.0-or-later, as inherited from the source tree it was extracted from.

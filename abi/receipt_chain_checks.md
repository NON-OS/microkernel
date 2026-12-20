# NRC v1: checking a receipt

This page covers what a checker does with each link, and the proof bundles
that carry a receipt.

## 4. What a checker does, link by link

Each step either passes or fails with the link name and the field that
failed. The checker reports the first failure and also every step after it,
marked as not reached. It runs offline.

1. `tests`: the seal count and the seal root are present. With the bundle
   test files, it recomputes the seal root from them.
2. `source`: with the source of the bundle, it recomputes the tree hash, and
   checks that every sealed path is in it at its sealed hash.
3. `build`: the tree hash equals link 2. With the ELF of the bundle, BLAKE3
   of it equals `elf_digest`. The digest of each inference record is that of an
   attached record (the Tide engine, proof by re-execution).
4. `proofs`: `sorry_count` is 0, and `extra_axioms` is the count the
   axiom profile lists beyond `propext`, `Classical.choice` and `Quot.sound`;
   every reader shows that count beside the seal. With the bundle proof
   sources, the checker recomputes `lean_tree_hash` and, where the Lean
   toolchain named in `toolchain` is present, runs the extraction drift check
   against the tree of link 2, `lake build`, and `check_axioms.sh`, and compares
   the profile with `profile_digest`. Without the toolchain this step checks
   the digests only, and says so; it never reports the proofs as re-checked.
5. `admission`: SHA-256 of `cert` equals the first 32 bytes of the body. The
   kind byte is 1, 2, 3 or 4, and it is shown exactly as it is. With the
   the trailer of the bundle, SHA-256 of it equals the verifier digest, and its STARK
   proof verifies (`nonos-proof-verify`) for `elf_digest`.
6. `results`: the seal root equals link 1, the ELF digest equals link those of 3,
   and the outcomes cover every sealed path, in path byte order, each once.
   The link passes only when every outcome is pass.
7. `quote`: the document parses and its quote verifies (`attest_receipt`,
   `nonos-attest-path`, never a second parser). Its qualifying data folds
   `L6`. Replaying its event log gives the quoted PCR 14, and the log holds
   link the body of 5. If the program is still running, the document registry
   holds an entry whose measurement is `elf_digest`, and its capabilities are
   the ones shown.
   A document that begins `NONOSPUB` is a publish document
   ([ADR 0003](../adr/0003-publish-time-quote.md)), read on its own path
   (`userland/nonos_receipt_check/src/steps/quote_publish.rs`): link 5 is of
   kind 4 with no certificate, links 1 to 6 are the receipt `nonos dev
   build` writes for the four values they carry (`build_shape` of
   `nonos_receipt`), its head is `L6`, and its quote over PCR 8 and 9 binds
   that head and the developer key and is signed by the publish key it
   names. The step passes with the note "quoted at publish, key not
   certified" and both PCR values.

Being proven at kind 4 does not make a program vendor software. Every reader
prints the kind as kind 4.

## 5. Proof bundles

A bundle is a receipt followed by attachments, so that a stranger can run
every step above with no network. An attachment is `kind u16`, a reserved
`u16` = 0, `len u32`, and then its bytes. The kinds are listed in the toml.
Each kind appears at most once, except test files and inference records.
Nothing leaves the machine as a bundle without the yes of the person, typed on
the trusted console path. A bundle can go out anonymously through
`capsule_prove`.

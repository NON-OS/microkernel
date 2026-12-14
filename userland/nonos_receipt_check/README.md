# nonos_receipt_check

The receipt checker of [abi/receipt_chain.md](../../abi/receipt_chain.md)
§4, offline. `nonos-verify <receipt>` and the install gate of the Agora run it;
it is `no_std` with `alloc`, so the same check runs on NØNOS, Linux and
macOS. The receipt is read by `nonos_receipt`, and the quote NONOSATT v5
document by `nsh_attest`, the one parser for it.

`check(bytes, mode)` runs the seven steps in order and returns a `Report`:
each step `Pass`, `Fail { field, why }` or `NotReached`. The first failure
ends the check, and every later step is marked not reached. Bytes that do
not decode fail at the link §2 refuses them in. A link out of order is
named at the earlier of the two links it could come from, so no failure is
reported after the link that holds its byte.

1. **tests**: the seal count is at most 256 and the seal root is present; a
   the program of the person carries no graph or prompt hash; with the test files,
   the seal root is theirs (task_graph.md §3).
2. **source**: with the source, its tree hash is link 2, and every sealed
   test is in it at its sealed bytes.
3. **build**: link 2 tree; with the ELF, its BLAKE3 is `elf_digest`; each
   inference digest is that of an attached record.
4. **proofs**: `sorry_count` is 0; the extra-axiom count is in the notes;
   with the Lean sources, `lean_tree_hash` is theirs. This crate never
   re-runs the proofs, and always notes `ProofsNotRechecked`.
5. **admission**: SHA-256 of the certificate is the first 32 of the event body
   bytes; the kind byte is 1 to 4 and noted exactly as it is; with the
   trailer, SHA-256 of it is the verifier digest.
6. **results**: link 1 seal root and link 3 ELF; one outcome per seal,
   in path byte order, each a sealed test; the step passes only when every
   outcome is pass.
7. **quote**: the document parses and its quote verifies (`nsh_attest`);
   the registry is complete; its challenge is L6; its log replays to every
   PCR it extends, 14 among them; and the log admitted link the capsule of 5 with
   the same certificate, verifier and kind. A document that begins
   `NONOSPUB` is a publish document (ADR 0003) and takes its own path
   (`src/steps/quote_publish.rs`): link 5 is kind 4 with no certificate,
   links 1 to 6 are the build shape, its head is L6, and its quote over
   PCR 8 and 9 checks with its signer name. It passes with the note
   `QuotedAtPublish`, shown as "quoted at publish, key not certified".

`Mode::Receipt` checks a receipt on its own: an artifact it does not carry
is a note. `Mode::Bundle` checks a proof bundle, which must carry every
artifact its links name; a missing one fails its step.

## The install gate

`admit(receipt, elf_digest)` is what the Agora calls before every install.
It admits a receipt or a proof bundle only when every step passes in
receipt mode and link 3 `elf_digest` is the BLAKE3 of the bytes about to
be installed. It returns the receipt id, the admission kind exactly as link
5 carries it, and the extra-axiom count for the seal. A failed step is
refused as `Refused::Step` with its link, field and reason; another
the receipt of program is `Refused::OtherElf`. Nothing installs with a warning.

## What it does not do

- The STARK proof of a kind 1 or 3 trailer is verified by the host
  `nonos-verify`, through `nonos-proof-verify`; this crate checks the
  the digest of the trailer only.
- It does not re-run the Lean proofs (step 4); the host does, where the
  toolchain the link names is present.
- A program no longer running has no registry entry to compare, so step 7
  notes `RegistryNotCompared`.
- Bytes no signature covers cannot be checked: the capsule count of the document,
  and TCG event data for which the firmware measured something else. A
  change to them still changes the receipt id (L7), which the Agora and a
  city seal pin.

## Tests

```sh
cd userland/nonos_receipt_check
cargo test
```

The quote in every test is a real NONOSATT v5 document, built and signed by
`nsh_attest_proofs`' own builders (mounted by path, with their scratch test
keys) over the L6 of the receipt.

- `tests/passes.rs`: an honest bundle passes every step and says what it
  did not re-check.
- `tests/steps.rs` and `tests/quote.rs`: the failures of each step, by field.
- `tests/gate.rs`: the gate admits an honest receipt for its ELF and
  refuses the receipt of another program, a failed step and a cut receipt.
- `tests/publish.rs`: a build receipt quoted at publish passes with its
  note and is admitted with the developer key; kinds 1 to 3, a receipt
  that claims more than a build, another head, another signing key, a
  changed PCR and a trailing byte are refused by field; every byte of the
  published receipt changed once is refused.
- `tests/one_byte.rs`: every byte of a bundle changed once. Measured on the
  test bundle (3,209 bytes; `cargo test --test one_byte -- --nocapture`,
  an x86_64 container): 2,284 fail at the step that reads them or earlier,
  283 fail at link 7 as `challenge` (bytes of links 1 to 6 that only the
  chain binds), and 642 are the unbound bytes of the document, each of which
  still changes the receipt id. After the first failure no step passes.

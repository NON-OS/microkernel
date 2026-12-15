# Internal review: NoxV4Verifier and NoxV4Openings

Internal code review. See `nox/vyper/docs/audit-scope.md` for the scope of an
independent audit. The contracts have received no third-party audit.

## Scope

| Item | Value |
|---|---|
| Pass | the first pass, on the sources before this tree was published |
| Files | `nox/vyper/src/NoxV4Verifier.vy`, `nox/vyper/src/NoxV4Openings.vy`, `v4_header.vy`, `v4_decode.vy`, `v4_transcript.vy`, `v4_program.vy`, `v4_compose.vy`, `v4_deep.vy`, `v4_trees.vy`, `v4_merkle.vy`, `v4_fri.vy` (1,182 lines) |
| Compiler | Vyper 0.4.3, `compiler.lock` |
| Specification | `nox/vyper/docs/specification-verifier.md` |
| Tests | `tests/test_v4_verifier.py` and `tests/test_v4_header.py`, `test_v4_decode.py`, `test_v4_transcript.py`, `test_v4_compose.py`, `test_v4_deep.py`, `test_v4_trees.py`, `test_v4_fri.py`, each against a Python model of the same step (`tests/v4_*.py`) |
| Audit-scope question | 3 |

## Depth of this pass

This pass read the entry points, the calldata handling, the pairing and
the constants, and mapped each verifier step to its tests. It did not
re-derive the field arithmetic of the composition, DEEP and FRI steps
line by line against the reference verifier; that remains for the
independent audit, and question 3 of the audit scope stays open.

## Surface

| Function | Caller | Effect |
|---|---|---|
| `verify(proof, words, program)` | anyone, view | True, or a revert, for a v4 attestation proof of the program image and public words |
| `check(proof, L, base, folds, positions)` | the verifier, view | the Merkle openings of the trace, composition and FRI layers |
| `PROVABLE_BITS`, `FUNDS_THRESHOLD_BITS`, `RELEASES_FUNDS`, `openings` | views | 78, 100, False, the paired openings contract |

No state, no funds, no owner.

## Findings

Severity: High (funds lost or taken), Medium (funds locked or a rule
broken under a plausible condition), Low (a narrow condition or a cost),
Note (a property to state, no change).

### V1 (Note) No funds depend on this verifier

`RELEASES_FUNDS` is `PROVABLE_BITS >= FUNDS_THRESHOLD_BITS`, 78 against
100, so False, and no contract of the set gates a payout on `verify`.
The shielded pool calls its own verifier, not this one. A reader of
`verify` gets at most 78 bits of soundness for these parameters, which
are not the 100.24-bit parameter set. Test: `test_it_releases_no_funds`.

### V2 (Note) The openings code is pinned

The constructor accepts only an openings contract whose code hash is
the pinned one, and refuses an address without code. The verifier
passes the decoded layout and challenges; the openings contract
re-reads the proof from its own calldata and rebases the layout to it.
Tests: `test_it_takes_only_the_pinned_openings_code`,
`test_it_needs_a_contract_for_its_openings`.

### V3 (Note) Calldata offsets

Both contracts find the proof bytes from the ABI head offset at
`msg.data[4:36]`, the same word the Vyper decoder uses for `proof`, so
the bytes decoded and the bytes read in place are the same bytes. The
program image is found the same way from the third head word, and its
length must be exactly the image length.

### V4 (Note) What the tests show

Every pinned proof verifies; a change of any byte, a cut or an extended
proof, other public words and another program image are refused; the
header must carry the magic, format, protocol and pinned parameter
id, with nine public words.
Tests: `test_each_pinned_proof_verifies`,
`test_a_changed_byte_anywhere_is_refused`,
`test_a_cut_or_extended_proof_is_refused`,
`test_other_words_or_another_image_are_refused`, and each step module
against its Python model.

## Open

- Question 3 of the audit scope: a line by line check of the
  composition, DEEP and FRI arithmetic against the reference verifier.

## Residual assumptions

- The Python models in `tests/v4_*.py` match the reference verifier.

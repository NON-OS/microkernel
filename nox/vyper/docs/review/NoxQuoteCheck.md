# Internal review: NoxQuoteCheck

Internal code review. See `nox/vyper/docs/audit-scope.md` for the scope of an
independent audit. The contracts have received no third-party audit.

## Scope

| Item | Value |
|---|---|
| Pass | the first pass, on the sources before this tree was published |
| Re-read | a second pass, before this tree was published: only how `bond_admit.vy` calls `check` (Q5, Q7); the parser, the fold and BLAKE3 were not read again |
| Files | `nox/vyper/src/NoxQuoteCheck.vy`, `bond_tpm.vy`, `bond_blake3.vy` (368 lines) |
| Compiler | Vyper 0.4.3, `compiler.lock` |
| Specification | `nox/vyper/docs/specification-verifier.md` (`check`); the kernel binding in `src/security/attest_doc` |
| Audit-scope questions | 4, 5 |

## Method

Byte by byte read of the quote parser against TPMS_ATTEST of type
TPM_ST_ATTEST_QUOTE; the posture fold read against the kernel fold; the
P256VERIFY call read against EIP-7951; the BLAKE3 implementation mapped
to its vector tests.

## Surface

One view function, `check(akX, akY, release, challenge, posture, quote,
sigR, sigS)`, which returns True or reverts. It holds no state and no
funds; the bond calls it by its pinned address.

## Findings

Severity: High (funds lost or taken), Medium (funds locked or a rule
broken under a plausible condition), Low (a narrow condition or a cost),
Note (a property to state, no change).

### Q1 (Note) What a passing quote proves

The quote must start with TPM_GENERATED and TPM_ST_ATTEST_QUOTE; carry a
qualified signer of at most 68 bytes; carry 32 bytes of extraData equal
to BLAKE3 of the bind context, the challenge and the posture; have the
last clock info byte equal to 1; carry one to four PCR banks of at most 8 select
bytes each and a 32-byte PCR digest; and end exactly there. The image id
is keccak-256 of the tag, the SHA-256 of the PCR selection (hash
algorithm included) and the PCR digest, and must equal the release.
Tests: `test_a_signed_quote_passes_and_every_change_is_refused`,
`test_fuzzed_quotes_read_as_the_reference_reads_them`,
`test_the_reference_cases_agree`.

### Q2 (Note) The posture is what the kernel folded

The posture fields are folded into the extraData the TPM signs, in the
byte order the kernel uses, so a quote passes only with the posture the
measured kernel reported. `check` then requires confined DMA (a vendor
of 1 to 4, enforcing), no unconfined grants and no identity devices.
Tests: `test_the_bond_folds_exactly_what_the_kernel_folds`,
`test_the_kernel_binding_and_its_gas`.

### Q3 (Low) The signature needs P256VERIFY at 0x100

The check calls the EIP-7951 precompile. On a chain without it the call
returns no output and every quote is refused, never accepted
(`test_a_chain_without_the_precompile_refuses`; `test_anvil_quote.py`
on osaka and prague, `nox/vyper/docs/release-check.md`). A deployment chain must
have the Osaka rules; mainnet and Sepolia do since Fusaka.

### Q4 (Note) High-s signatures pass

P256VERIFY accepts both s and n - s. A second signature for the same
quote gains nothing: the challenge holds a recent block hash, the bond
and the machine id, so a quote serves one registration or reattestation
of one machine.

### Q5 (Note) The attestation key is not tied to a TPM on chain

`check` verifies the signature with the key it is given, and nothing on
chain shows that the key lives in a TPM. Enrolment roots were
removed: the bond passes any key a registration names, so a software
key passes `check`. That the key belongs to the TPM of the endorsement
key is checked off chain by the jurors of a TPM challenge
(TPM2_MakeCredential and TPM2_ActivateCredential, and the endorsement
certificate against pinned vendor roots), and a machine found not
genuine is slashed through `slashFor`, half to the challenger. A daily
audit challenges one machine drawn by draw weight. See
`NoxTpmChallenge.md` and `NoxMachineBond.md` B8 and B10. Every property
in Q1 and Q2 therefore holds for a fake only until it is challenged.

### Q6 (Note) BLAKE3

`bond_blake3.vy` hashes the bound data in one chunk. Tests:
`test_the_official_vectors_of_one_chunk`, `test_every_block_edge`,
`test_fuzzed_inputs` against the reference implementation.

### Q7 (Note) The owner is not in the challenge

The challenge the bond passes binds the operator, not the owner. Now
the bond accepts `register` only from that operator, which
closes `NoxMachineBond.md` B1 without a change to the challenge or to
this contract.

## Residual assumptions

- The TPM signs only TPMS_ATTEST it generated (TPM_GENERATED).
- A majority of bonded stake is genuine machines with honest jurors, who
  find a fake attestation key in a TPM challenge (Q5).
- EIP-7951 semantics as specified.

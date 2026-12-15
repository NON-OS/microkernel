# Audit scope

This page defines what an audit of the set covers, what it receives, and
what is excluded. None of the contracts has been audited.

## In scope

Every file in `nox/vyper/src`, compiled with the Vyper release pinned in
`nox/vyper/compiler.lock` (0.4.3, by wheel hash). `nox/vyper/tools/audit_scope.py`
writes the table below from the tree: each file is in exactly one area,
and its lines are counted with `wc -l`. A module used by several
contracts is counted in the area of the one it was written for
(`nox_flow.vy` under the settlement; the bond, the jury, the registry,
the proof bounty and the chunk escrow use it too, and the chunk escrow
uses `settle_ledger.vy`, `settle_pools.vy` and `fee_split.vy`).

<!-- audit_scope.py: begin -->
| Area | Files | Lines |
|---|---|---:|
| STARK verifier | `NoxV4Openings.vy`, `NoxV4Verifier.vy`, `v4_compose.vy`, `v4_decode.vy`, `v4_deep.vy`, `v4_fri.vy`, `v4_header.vy`, `v4_merkle.vy`, `v4_program.vy`, `v4_transcript.vy`, `v4_trees.vy` | 1,181 |
| quote check | `NoxQuoteCheck.vy`, `bond_blake3.vy`, `bond_tpm.vy` | 368 |
| machine bond | `NoxMachineBond.vy`, `bond_admit.vy`, `bond_draw.vy`, `bond_exit.vy`, `bond_reward.vy`, `bond_slash.vy`, `bond_state.vy` | 1,899 |
| settlement | `NoxWorkSettlement.vy`, `channel_vouchers.vy`, `eip712_sig.vy`, `fee_split.vy`, `nox_flow.vy`, `settle_bounties.vy`, `settle_bounty_close.vy`, `settle_channel_views.vy`, `settle_channels.vy`, `settle_disputes.vy`, `settle_ledger.vy`, `settle_listings.vy`, `settle_orders.vy`, `settle_pools.vy` | 1,817 |
| jury | `NoxJury.vy`, `block_mix.vy`, `jury_appeal.vy`, `jury_draw.vy`, `jury_seats.vy`, `jury_state.vy`, `jury_verdict.vy`, `jury_votes.vy` | 988 |
| TPM challenge | `NoxTpmChallenge.vy`, `tpm_audit.vy`, `tpm_challenges.vy`, `tpm_state.vy` | 347 |
| release registry | `NoxReleaseRegistry.vy`, `registry_anchors.vy`, `registry_challenges.vy`, `registry_state.vy` | 529 |
| listing registry | `NoxListingRegistry.vy` | 178 |
| proof anchor | `NoxProofAnchor.vy` | 61 |
| shielded pool | `NoxShieldPool.vy`, `shield_payout.vy`, `shield_record.vy`, `shield_ring.vy`, `shield_spend.vy`, `shield_statement.vy` | 406 |
| chunk escrow | `NoxChunkEscrow.vy`, `NoxDepositForwarder.vy`, `escrow_chunk.vy` | 617 |
| proof bounty | `NoxProofBounty.vy`, `proof_claims.vy`, `proof_judging.vy`, `proof_seal.vy`, `proof_state.vy` | 756 |
| interfaces | `INoxBountyBond.vyi`, `INoxBountyJury.vyi`, `INoxJuryBond.vyi`, `INoxJuryOpen.vyi`, `INoxMachineBond.vyi`, `INoxRegistryBond.vyi`, `INoxTpmBond.vyi`, `INoxV4Openings.vyi`, `IVerdictSink.vyi` | 806 |
| all | 76 files | 9,953 |

The sha256 of `nox/vyper/docs/audit-freeze.sha256` is `5ae4e8b7a87ca0085b4de40b1ca3e6be69c15ee9bf72843022fc31c0dd60f0dd`.
<!-- audit_scope.py: end -->

## The freeze

`nox/vyper/docs/audit-freeze.sha256` holds the sha256 of every file of the set. An
auditor checks a tree against it from `nox/vyper`:

```sh
sha256sum -c docs/audit-freeze.sha256
python3 -I tools/audit_scope.py --check
```

The second fails when the table or the freeze no longer match the
sources, so a change to the audited set shows in the diff of this page.

Also in scope:

- `nox/vyper/tools/deploy_plan.py`: the thirteen creation transactions, the token
  checks (decimals, supply bound, final implementation against
  `nox/vyper/tools/final_token_pin.json`) and the read-only self-check.
- `nox/vyper/tools/shield_plan.py`: the creation transaction of the shielded pool and
  its self-check.

## Questions for the auditors

1. Can any caller change a parameter, a pairing or a balance outside the
   rules in `specification.md`?
2. Does every contract always hold at least what it owes?
3. Does the verifier accept a proof that `nox_verify` v4 refuses, or
   refuse one that it accepts?
4. Does `NoxQuoteCheck` accept a quote whose binding, PCRs, signature or
   DMA posture the definition of the kernel refuses?
5. Can a machine bond on, or stay active on, a release that is neither a
   genesis release within 180 days nor reproduced?
6. Can jury seats be bought, predicted or replayed beyond what
   `threat-model.md` states? In particular, can anyone but the
   proposer of the slot before a draw or audit seed block choose its
   seed, or make a draw or audit take a header that is not that of the
   block (`block_mix.vy`)?
7. Does any rounding pay out more than was set aside?
8. Does the shielded pool pay out more than was deposited for any asset,
   or accept a nullifier twice?
9. Does the deployment plan reproduce the audited bytecode, pairings and
   parameters, and does its self-check detect a deviation?
10. Can a chunk escrow order be released, refunded or swept other than as
    `specification.md` states, or a deposit address drained by anyone but
    the escrow for its own order?
11. Does the on-chain chunk check accept a good chunk as bad, or refuse a
    bad chunk whose paths and key are the order?
12. Does every proof bounty closing credit exactly its reward and fee, and
    does the fallback serve anything but `seal(bytes32,bytes32,bytes[5])`?

## Materials

- The Lean modules in `formal/Formal/Nox`, with the axiom check
  `formal/scripts/check_axioms.sh` (`verification.md`).
- `tests/spec.py`, the Lean specification as a Python oracle, and the
  `tests/v4_*.py` mirrors of the Rust v4 verifier.
- The titanoboa suites, stateful and fuzzed, and the halmos checks in
  `symbolic/` (`verification.md`).
- The differential suites against the Solidity reference in
  `nox/package/contracts`, which serves as an oracle and is not deployed.
- Test vectors: three v4 attestation proofs and their transcripts
  (`tests/vectors/v4`), the kernel binding (`tests/vectors/binding.json`),
  Poseidon2 and shielded record vectors. TPM quotes are signed by test keys
  only.

## Out of scope

- The Solidity reference in `nox/package/contracts`.
- The $NOX token itself, except for the three properties the set relies
  on (`threat-model.md`).
- The proof verifier of the shielded pool, which is not part of this set.
- The kernel, the TPM firmware, the Rust prover and verifier, and the
  wallet. The OS encoder of bond calls
  (`userland/nonos_nox_work/src/bond_calls.rs`) is held to the compiled
  ABI by `tests/test_bond_calls.py`, its jury calls and seed plan
  (`jury_calls.rs`, `jury_plan.rs`) and header encoder
  (`userland/nonos_eth_rpc/src/block_header.rs`) by `tests/test_jury_calls.py`
  and `tests/test_block_mix.py`, and its juror step and panel reader
  (`jury_step.rs`, `jury_view.rs`) by `tests/test_jury_step.py`.
- Front ends, RPC providers and the chain itself.

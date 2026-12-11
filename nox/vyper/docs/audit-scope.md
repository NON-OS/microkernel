# Audit scope

This page defines what an audit of the set covers, what it receives, and
what is excluded. None of the contracts has been audited.

## In scope

Every file in `nox/vyper/src`, compiled with the Vyper release pinned in
`nox/vyper/compiler.lock` (0.4.3, by wheel hash):

| Area | Files | Lines |
|---|---|---:|
| STARK verifier | `NoxV4Verifier.vy`, `NoxV4Openings.vy`, `v4_*.vy` | 1,182 |
| quote check | `NoxQuoteCheck.vy`, `bond_tpm.vy`, `bond_blake3.vy` | 368 |
| machine bond | `NoxMachineBond.vy`, `bond_state.vy`, `bond_admit.vy`, `bond_exit.vy`, `bond_slash.vy`, `bond_reward.vy`, `bond_draw.vy` | 1,250 |
| settlement | `NoxWorkSettlement.vy`, `settle_*.vy`, `fee_split.vy`, `nox_flow.vy`, `channel_vouchers.vy`, `eip712_sig.vy` | 1,627 |
| jury | `NoxJury.vy`, `jury_*.vy` | 752 |
| release registry | `NoxReleaseRegistry.vy`, `registry_*.vy` | 484 |
| shielded pool | `NoxShieldPool.vy`, `shield_*.vy` | 397 |
| chunk escrow | `NoxChunkEscrow.vy`, `NoxDepositForwarder.vy`, `escrow_chunk.vy` | 617 |
| proof bounty | `NoxProofBounty.vy`, `proof_*.vy` | 742 |
| interfaces | `*.vyi` | 597 |

Each count is `cat FILES | wc -l` run in `src/` over the files of its row.
`nox_flow.vy` is counted once, under the settlement, and is also used by
the bond, the jury, the registry, the proof bounty and the chunk escrow;
the chunk escrow also uses `settle_ledger.vy`, `settle_pools.vy` and
`fee_split.vy`, counted under the settlement.

Also in scope:

- `tools/deploy_plan.py`: the ten creation transactions, the token
  checks (decimals, supply bound, final implementation against
  `tools/final_token_pin.json`) and the read-only self-check.
- `tools/shield_plan.py`: the creation transaction of the shielded pool and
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
   `threat-model.md` states?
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
  ABI by `tests/test_bond_calls.py`.
- Front ends, RPC providers and the chain itself.

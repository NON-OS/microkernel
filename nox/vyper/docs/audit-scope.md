# NOX contracts: audit scope

This page defines what an audit of the NOX contracts covers, what it
receives, and what is excluded. Mainnet deployment waits for two
independent audits, a legal review and the decision of the deployer (release
item E-10). Until then nothing is deployed outside a local fork.

## In scope

Every file in `nox/vyper/src`, compiled with the Vyper release pinned in
`nox/vyper/compiler.lock` (0.4.3, by wheel hash):

| Area | Files | Lines |
|---|---|---|
| STARK verifier | `NoxV4Verifier.vy`, `NoxV4Openings.vy`, `v4_*.vy` | 1,170 |
| quote check | `NoxQuoteCheck.vy`, `bond_tpm.vy`, `bond_blake3.vy` | 350 |
| machine bond | `NoxMachineBond.vy`, `bond_state.vy`, `bond_admit.vy`, `bond_exit.vy`, `bond_slash.vy`, `bond_reward.vy`, `bond_draw.vy` | 1,037 |
| settlement | `NoxWorkSettlement.vy`, `settle_*.vy`, `fee_split.vy`, `nox_flow.vy`, `channel_vouchers.vy`, `eip712_sig.vy` | 1,361 |
| jury | `NoxJury.vy`, `jury_*.vy` | 657 |
| release registry | `NoxReleaseRegistry.vy`, `registry_*.vy` | 399 |
| interfaces | `*.vyi` | |

Also in scope:

- `tools/deploy_plan.py`, which builds the seven deployment transactions,
  checks the token ($NOX: 18 decimals, the supply bound, its final
  implementation) and the read-only self-check the deployer runs
  afterwards.

## Questions for the auditors

1. Can any caller change a parameter, a pairing or a balance outside the
   rules in `specification.md`?
2. Does every contract always hold at least what it owes?
3. Does the verifier accept any proof that `nox_verify` v4 refuses, or
   refuse one that it accepts? The proof is read in place from calldata,
   with a bound on every count and every field word below p.
4. Does `NoxQuoteCheck` accept a quote whose binding, PCRs, signature or
   DMA posture the definition of the kernel would refuse?
5. Can a machine bond on, or stay on, a release that is neither genesis
   within 180 days nor reproduced?
6. Can jury seats be bought, predicted or replayed, other than as the
   threat model states?
7. Does any rounding pay out more than was set aside?
8. Does the deployment plan reproduce the audited bytecode, pairings and
   parameters, and does its self-check detect a deviation?

## What the auditors receive

- **The behaviour.** The Lean modules in `formal/Formal/Nox` (among them
  `Fee`, `Cap`, `Ledger`, `Solvency`, `Reward`, `Jury`, `Privilege`,
  `Deploy` and `Token`), with the axiom census
  `formal/scripts/check_axioms.sh`.
- **Python oracles.** `tests/spec.py` follows the Lean specification. The
  `tests/v4_*.py` files are line-by-line mirrors of the Rust v4 verifier.
- **Tests.** The stateful and fuzzed titanoboa suites, listed with what
  each shows in `nox/vyper/README.md`.
- **Differential tests.** The Vyper contracts are compared with the
  Solidity reference in `nox/package/contracts`, which serves as the
  oracle and is not deployed.
- **Symbolic checks.** halmos checks of the compiled bytecode, in
  `symbolic/`. `check_split_work` has no answer yet; the README records
  each result.
- **Test vectors.** Three v4 proofs and their transcripts. The kernel
  attest bindings come from `binding.rs` and `release_set.rs`. TPM quotes
  are signed by test keys only.

## Out of scope

- The Solidity reference in `nox/package/contracts`.
- The $NOX token itself (its final implementation is reviewed with its own
  proofs), except for the three properties the set relies on, listed in
  `specification.md`.
- The kernel, the TPM firmware, the Rust prover and verifier, and the
  wallet. The encoders of the wallet are held to the compiled ABI by
  `tests/test_bond_calls.py`.
- Front ends, RPC providers and the chain itself.

## Known limits, stated ahead

- The verifier gives 78 provable bits, the round errors summed. It moves no funds; a verifier of
  100 bits or more is planned as a separate deployment.
- echidna and medusa do not run Vyper 0.4.3 here, so stateful fuzzing uses
  titanoboa.
- No fork run against mainnet state has been recorded yet (release item
  E-12).

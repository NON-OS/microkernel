# Verification

This page lists every check held against the contracts: the two source
checkers, the titanoboa test suites, the halmos checks of the compiled
bytecode, and the Lean theorems. Commands run from `nox/vyper` unless
stated.

## Source checkers

```sh
python3 -I tools/check_no_privilege.py src/*.vy
python3 -I tools/check_reentrancy.py src/*.vy
```

Each parses every file with the parser of the pinned compiler and exits 1 on a
finding; on the current sources each prints `67 files, 0 findings`.

`check_no_privilege.py` refuses `selfdestruct`, a code-deploying builtin,
`tx.origin`, a `raw_call` other than a literal static call or a bounded
payout (literal `revert_on_failure=False`, gas at most 100,000 given as a
literal or constant, no delegate flag), a comparison of `msg.sender` with
a contract-wide value, and an external function or contract-wide variable
with a governance name (owner, admin, guardian, timelock, pause, upgrade,
`set_` and others). It admits two narrow forms: `create_minimal_proxy_to`
of an immutable marked `# paired:` with a salt and no value (the chunk
escrow deposit addresses), and an external function named only as a
setter, marked `# own record:` on its `def` line, that compares
`msg.sender` with the role of one object (the proof bounty `setSealKey`).
`check_reentrancy.py` refuses an external function
without `@nonreentrant` that reaches an `extcall`, a `send` or a non-static
`raw_call`, directly, through an internal function or through a module.
`tests/test_no_privilege.py` and `tests/test_reentrancy_check.py` show
each checker refusing the patterns it names.
`tools/audit_scope.py --check` holds the scope table and the freeze of
`audit-scope.md` to the sources (`tests/test_audit_scope.py`).

## Test suites

```sh
pip install --require-hashes -r compiler.lock
pip install -r tests/requirements.txt
tools/run_tests.sh pytest.log
```

`run_tests.sh` runs each test file in its own process and appends every
report to the log. The differential suites need the Solidity reference
built first (`cd nox/package/contracts && python3 -I tools/fetch_deps.py
&& forge build --no-lint`); without it they skip, and with
`NOX_REQUIRE_REFERENCE=1` they fail instead.

| Area | Files | What they show |
|---|---|---|
| fee and ledger | `test_fee_split.py`, `test_ledger.py`, `test_ledger_invariant.py` | the split equals `Fee.lean` on fuzzed amounts over all of `uint256` and on boundaries; the cap schedule; exact pool shares; fee tokens refused; under random sequences, balance equals credit plus held plus pooled, held stays under the cap, and the credit of the team falls only on its own withdrawal |
| listings, orders, channels | `test_orders.py`, `test_channels.py` | signed listings and refused statements, paid and escrowed purchases with the exact split, stake freed after delisting; cumulative vouchers, a replay skipped, forged and high-s signatures refused, a settle and a close at expiry plus grace losing no wei |
| disputes and juries | `test_disputes.py`, `test_jury.py` | contested deliveries, score challenges and bounties judged by the real jury; the draw, commit and reveal, a verdict equal to `Jury.lean` on fuzzed votes, forfeits, redraws and appeals |
| machine bond | `test_bond.py`, `test_bond_invariant.py`, `test_bond_reward.py`, `test_bond_draw.py` | every registration refusal, genesis expiry, exit, slashes and forfeits; under fuzzed runs, every token in the bond is a bond, credit, reserve or carry to the wei, pending harvests stay within the reserve, and the draw tree matches a plain list |
| quote check | `test_bond_tpm.py`, `test_bond_blake3.py`, `test_bond_calls.py` | quotes read and refused exactly as the reference parser does; BLAKE3 equal to the Rust crate and the binding of the kernel; the call encoders of the OS equal to the compiled ABI |
| registry | `test_registry.py` | fuzzed runs side by side with the reference registry: the same calls accepted and refused, the same credits, locks and reproduced releases |
| chunk escrow | `test_escrow.py`, `test_escrow_invariant.py` | every function and revert of `NoxChunkEscrow` and `NoxDepositForwarder` on chunks, trees, keys and deposit addresses derived as `userland/nonos_nox_chunks` derives them; under random sequences the results of `Escrow*.lean` and `Forwarder.lean`: held exactly the open orders, balance exactly credit plus held plus pooled, a refund whole, a closed order unchanged, no deposit address moved by the call of another order, `fundFrom` exact |
| proof bounty | `test_bounty.py`, `test_bounty_invariant.py`, `test_differential_bounty.py` | every function, revert and verdict branch of `NoxProofBounty`, the OS `seal(bytes32,bytes32,bytes[5])` through the fallback; under random sequences the results of `Bounty*.lean` (P8, P14, P15, the cover, `payout_whole`, `closes_once`, P22 and P24) and every claim lock released; against the Solidity reference on fuzzed bounties, every observable agrees |
| the set together | `test_nox_deploy.py`, `test_nox_access.py`, `test_market_invariant.py`, `test_gas_table.py` | the contracts deployed with their pairings: registration, attestation, challenge and slash; paid, escrowed and bounty paths ending in withdrawals; under random sequences no token is created or lost; the gas table in `gas.md` |
| draw seed | `test_block_mix.py`, `test_jury_draw_grind.py`, `test_tpm_audit_world.py`, `test_jury_calls.py`, `test_jury_step.py` | the mix read from field 13 equals an independent RLP decoder on headers from London to past Prague; a header not whole, not post-merge or not hashing to the block is refused; a proof only up to 128 blocks and the hash only after; on anvil from Cancun to Osaka and on mainnet headers through a fork, the header a node gives proves the mix it reports; a ground draw or audit seed block moves no seat and no audit; the jury calls and the seed plan of the OS (`nonos_nox_work`) are what the contracts take in the block each call lands in; at each point of a panel, from its draw to its finalize, reopen or failure, the step the OS names is one the jury takes, and a wait is one where it takes none |
| TPM audit | `test_tpm_audit.py` | once per epoch, in its window, anyone opens a free challenge on the drawn machine and takes half the bond of a fake; outside the window, twice, or with no draw weight it is refused |
| TPM challenge | `test_tpm_challenge.py` | a not-genuine verdict slashes the machine for the challenger; a genuine one clears it; the winners share the fee and the remainder burns; a failed jury burns the fee; one open challenge per machine, none without bond or jury; only the jury delivers; the bond registers with no list and only its named challenge slashes |
| deployment and privilege | `test_deploy_plan.py`, `test_deploy_privilege.py`, `test_no_privilege.py`, `test_reentrancy_check.py`, `test_size.py` | the plan deploys and self-checks; `Deploy.lean` tables equal the compiled ABI of all thirteen contracts, every paired function refuses an ordinary account, and each paired gate refuses every contract of the set the tables leave out; the checkers; every contract under EIP-170 |
| listing registry and proof anchor | `test_listing_registry.py`, `test_listing_invariant.py`, `test_proof_anchor.py`, `test_os_abi.py` | every function and revert of `NoxListingRegistry` and `NoxProofAnchor`; the listing id as marketplace_abi derives it; the Published and Withdrawn logs parsed byte for byte as `settle_proto/src/registry_log.rs` parses them, URIs of 1 to 256 bytes; `releaseOf` and `anchoredAt` answers in the word counts the landed check of the wallet reads; the publish and withdraw rules against `NoxMachineBond` with a registered machine that then requests exit; under random sequences by four machines, a stranger and machines turning inactive, every call accepted exactly when a Python model accepts it, every row equal to those of the model, a row bound to its first machine for good, a withdrawn row unchanged, and the rows `registry_current.rs` would build from the logs equal to the live rows of the model; the first anchoring of a triple kept; the OS kinds 6 to 8 and views 40, 41 and 50 against the compiled ABI |
| differential | `test_differential.py`, `test_differential_jury.py`, `test_differential_bounty.py` | the settlement, jury and proof bounty against the Solidity reference in `nox/package/contracts` on fuzzed sequences; every observable agrees except the fee split of the settlement, which differs by design |
| STARK verifier | `test_v4_header.py`, `test_v4_decode.py`, `test_v4_trees.py`, `test_v4_transcript.py`, `test_v4_fri.py`, `test_v4_deep.py`, `test_v4_compose.py`, `test_v4_verifier.py` | each stage against a line-by-line Python mirror of the Rust v4 verifier on the three pinned attestation proofs and fuzzed changes; the two contracts end to end, every sampled byte change refused |
| shielded pool | `test_shield_pool.py`, `test_shield_record.py`, `test_shield_conservation.py`, `test_shield_trust.py`, `test_shield_plan.py`, `test_shield_notes.py`, `test_shield_change.py`, `test_shield_gas.py` | every refusal and the root window; the record against pinned vectors; per asset, holdings equal unspent notes plus credits under random sequences; no role or restricted entry; the deployment plan |
| node-gated | `test_anvil_quote.py`, `test_fork_market.py`, `test_final_pin.py`, `test_fork_burn.py`, `test_fork_wallet_publish.py`, `test_devnet_flows.py`, `test_deploy_rehearsal.py`, `test_shield_fork.py` | see `release-check.md`; `test_devnet_flows.py` runs the ten flows of `devnet-flows.md` on a devnet it starts, with a swtpm as the TPM (`test_devnet_tpm.py` holds the juror check alone and needs only swtpm and tpm2-tools); `test_shield_fork.py` runs when `anvil` is on `PATH` or named by `NOX_ANVIL`, or on the running local node `NOX_SHIELD_NODE` names |

### Stateful fuzzing

The invariant suites use Hypothesis stateful machines on titanoboa:
`test_ledger_invariant.py`, `test_bond_invariant.py`,
`test_bond_reward.py`, `test_bond_draw.py`, `test_market_invariant.py`,
`test_registry.py`, `test_differential.py`, `test_escrow_invariant.py`,
`test_bounty_invariant.py`, `test_listing_invariant.py`,
`test_shield_conservation.py`. `NOX_DEEP=N` raises each of the first ten to at least N sequences
(`tests/conftest.py`, `runs`); `SHIELD_EXAMPLES=N` sets the last. A failure
replays with the same `NOX_DEEP` and `--hypothesis-seed`. The nightly
depth of the seven deep suites also runs as a grid of small chunks
(`nox/vyper/tools/fuzz_grid.py`); its results and log hashes are in
`nox/vyper/docs/fuzz-results.md`. echidna and medusa are not used.

## Halmos checks

halmos runs on the bytecode in `symbolic/src/VyperBytecode.sol`, which
`nox/vyper/tools/gen_bytecode.py` writes from the pinned compiler (`--check`
compares). The checks are in `symbolic/test/Ledger.t.sol` (fee split,
cap, privilege, on `tests/harness/ledger_harness.vy`) and
`symbolic/test/BondReward.t.sol` (slash shares, on
`tests/harness/bond_reward_harness.vy`, bonds below 2^64) and
`symbolic/test/BountyShare.t.sol` (the equal shares of the proof bounty, on
`tests/harness/proof_share_harness.vy`) and `symbolic/test/ProofAnchor.t.sol`
(on `nox/vyper/src/NoxProofAnchor.vy` itself).

```sh
tools/run_halmos.sh
```

runs the nineteen checks below and fails unless each passes. Fifteen run
on the default solver of halmos; the three share checks run with
`--storage-layout generic --loop 4` and fail if a loop is left
unexplored, and `check_first_anchor_kept` with `--storage-layout
generic`. The three split bounds and `check_slash_two_covered` run under
`nox/vyper/tools/halmos_solver.sh` (below).

| Check | Property | Lean |
|---|---|---|
| `check_split_sum` | the parts sum to a tenth of the amount | `split_sum` |
| `check_split_is_lean_parts` | the bytecode fee and parts equal `feeOf` and `parts` for every amount | `parts`, `feeOf` |
| `check_split_team` | the team part is 30% of the fee, under one wei short | `team_bounds` |
| `check_split_creators` | the creators part is 20% of the fee, under one wei short | `creators_bounds` |
| `check_split_work` | the work part is 50% of the fee, at most 1.8 wei over | `work_bounds` |
| `check_cap_bounds` | start <= cap <= ceiling at every time | `capAt_le_ceiling` |
| `check_cap_monotone` | the cap never falls | `capAt_mono` |
| `check_cap_doubles` | one more year doubles the cap, up to the ceiling | `capAt_eq` |
| `check_no_caller_changes_parameters` | no caller, through any ledger function or an unknown selector with any arguments, changes `team` or the cap schedule | `caller_irrelevant` |
| `check_slash_two_accounted`, `check_slash_three_accounted` | after a slash with two or three stakers, every token is a bond, credit, reserve or carry | `Reward.lean` |
| `check_slash_two_covered` | two stakers, one slashed: what the survivor may harvest is within the reserve | `Reward.pending_le_owed` |
| `check_slash_last_burns` | slashing the last active staker credits half to the prover and burns the rest; the supply drops by exactly that (review T1) | `Reward.lean` |
| `check_harvest_two_covered` | after the survivor harvests, what it is still owed is within the reserve | `Reward.lean`, `harvest` |
| `check_harvest_two_accounted` | the same, every token accounted | `Reward.lean` |
| `check_shares_whole` | three equal shares and the remainder make exactly the amount, out of exactly as much held, for any recipients | `Bounty.lean`, `shares_amt` |
| `check_shares_equal` | two distinct recipients get `amount / 2` each and the remainder, burned by the caller, is the rest, under two wei | `shares`, `evenSplit` |
| `check_shares_none` | with no recipient all of it is the remainder, burned by the caller | `evenSplit` |
| `check_first_anchor_kept` | after any caller anchors a nonzero hash under kind 1, any later `anchor` call by any caller with any arguments, at a later block, leaves that the block of triple unchanged | none |

The money moves of the chunk escrow are `settle_ledger.vy`, whose split and
cap the checks above cover; no escrow-specific halmos check is added.
`NoxListingRegistry` has no halmos check: its rules depend on answers of
the bond, which the stateful suite above covers with the test bond.

### The integer solver

The split bounds and the slash coverage checks multiply and divide 256-bit
words. On the default solver of halmos each times out; bitwuzla, run by
hand, passed the team and creators bounds and gave no result on the
others. Read as integers the same claims are linear, or nearly so.
`nox/vyper/tools/halmos_solver.sh` is the solver command of these checks. halmos
first asks about a path with multiplication and division left as unknown
functions; that question goes to yices, as by default. When the answer
needs them halmos asks again with both defined, and that question goes to
z3 with its integer solver for bit-vectors (`smt.bv.solver=2`). Both
binaries are the ones halmos 0.3.3 pins (z3 4.12.6, yices 2.6.4). The four
checks pass in under a second each.

A solver that answered unsat to everything would pass them too, so
`nox/vyper/tools/run_halmos.sh` also runs two controls, false claims on the same
bytecode under the same solver command:

| Control | False claim | Required |
|---|---|---|
| `control_split_work_bound` | the work part is at most 1.4 wei over half the fee (it reaches 1.5, as at amount 30) | `[FAIL]` with a counterexample |
| `control_slash_two_strict` | the share of the survivor is strictly under the reserve | not proved: `[FAIL]` or `[TIMEOUT]` |

On the slash harness, the integer solver proves a true claim but builds no
model for a false one: it answers unknown, which halmos prints as a
timeout. So the second control shows the claim is not proved, and gives
no counterexample.

`check_slash_three_covered` (three stakers, one slashed, both survivors
together within the reserve) has no recorded pass on any solver. The
rounding is not the obstacle: the same claim, stated over 64-bit inputs
with the pot written as `ACC * (c - c / 2)`, is unsat in under a second
on the integer solver of z3. halmos instead normalizes the pot to
`ACC * c + (2**256 - ACC) * (c / 2)`, a subtraction that wraps at 256
bits, and on that form the goal alone times out on z3 (both modes),
cvc5 (both modes) and bitwuzla. A hint stating the two forms equal does
not help either; the integer mode of z3 4.12 fails to validate its own
model on that hint. It is run by hand, from `nox/vyper/symbolic`:

```sh
halmos --function check_slash_three_covered --solver-command ../tools/halmos_solver.sh --solver-timeout-assertion 0
```

The sound query changes tried, and why none is a pass, are in
`nox/vyper/docs/verification-slash-three.md`.

It is carried by a CI check on the same bytecode and by named Lean
theorems. The four checks above keep their carriers as well, so none of
them rests on the integer solver alone:

| Check | CI check | Lean theorems |
|---|---|---|
| `check_split_team` | `check_split_is_lean_parts` | `team_bounds` |
| `check_split_creators` | `check_split_is_lean_parts` | `creators_bounds` |
| `check_split_work` | `check_split_is_lean_parts` | `work_bounds` |
| `check_slash_two_covered` | `check_slash_two_accounted` | `Reward.distribute`, `Reward.leave`, `Reward.pending_le_owed` |
| `check_slash_three_covered` | `check_slash_three_accounted` | `Reward.distribute`, `Reward.leave`, `Reward.pending_le_owed` |

For the split, the CI check proves the bytecode computes exactly the
`parts` of `Fee.lean`, so the Lean bounds hold of the bytecode. For a
slash, the CI check proves every token is a bond, credit, reserve or
carry; `distribute` keeps the reserve covering what is owed when the
slashed stake is shared out, `leave` keeps it when the slashed staker
goes, and `pending_le_owed` bounds what each survivor can claim; the
fuzzed bond suites run the same claim on the bytecode.
`tests/test_carried_checks.py` fails when a check leaves CI without a
carrier, when one of the four leaves the integer solver run or its
controls go, or when a carrier theorem is lost or rests on an axiom
beyond `propext`, `Quot.sound` and `Classical.choice`.

## Lean theorems

The specification is in `formal/Formal/Nox`, built with Lean
4.15.0 (`formal/lean-toolchain`):

```sh
cd formal
lake build
scripts/check_axioms.sh
```

`check_axioms.sh` fails if any headline theorem rests on an axiom other
than `propext`, `Classical.choice` and `Quot.sound`, or if the sources
contain `sorry`, `admit` or an axiom declaration.

| Module | Theorems |
|---|---|
| `Fee.lean` | `split_sum`, `team_bounds`, `creators_bounds`, `work_bounds`, `split_exact`, `no_overflow`, `no_underflow` |
| `Cap.lean`, `Solvency.lean` | `capAt_le_ceiling`, `capAt_saturates`, `capAt_mono`, `capAt_eq`, `reachable_solvent`, `reachable_held_le_cap` |
| `Privilege.lean` | `caller_irrelevant`, `team_no_power`, `withdraw_own`, `team_only_receives`, `settle_pays` |
| `Reward.lean` | `distribute`, `harvest`, `pending_le_owed`, `ceilDiv_le`, `join`, `leave` |
| `BondLedger.lean`, `BondCover.lean` | `bond_ledger`, `bond_solvent`; `bond_cov`, `claim_ok`, `slash_ok`, `forfeit_ok` |
| `BondPair.lean` | `lock_only_lockers`, `lockers_fixed`, `locked_le_bond`, `unpaired_cannot_lock` |
| `Jury.lean` | `majority_decides`, `no_quorum_no_verdict`, `jury_fee_conserved` |
| `Deploy.lean` | `verifiers_stateless`, `gates_name_only_the_set`, `every_call_is_admitted`, `every_call_starts_in_public`, `every_admission_is_exercised` |
| `Token.lean` | `transfer_keeps_sum`, `note_holds_supply` |
| `Shield.lean`, `ShieldLedger.lean`, `ShieldTree.lean`, `ShieldConserve.lean` | `paid_from_notes`, `pool_ledger`, `insList_good`, `eth_conserves`, `token_conserves`, `six_lt` |
| `Escrow.lean`, `EscrowInv.lean`, `EscrowRun.lean`, `Forwarder.lean` | `held_exact`, `esc_solvent`, `never_stuck`, `refund_whole`, `settles_once`; `fwd_own`, `fundFrom_exact`, `fwd_inv`, `fwd_solv` (held to `NoxChunkEscrow` by `test_escrow_invariant.py`) |
| `Bounty.lean`, `BountyInv.lean`, `BountyRun.lean` | `bounty_balance`, `bounty_held`, `bounty_cover`, `payout_whole`, `closes_once`, `no_proof_refund`, `default_pays_claimants` (held to `NoxProofBounty` by `test_bounty_invariant.py`) |

The theorem names are listed by `grep -oE "^theorem [A-Za-z_0-9']+"
formal/Formal/Nox/*.lean`. What the set assumes of the token is the
hypothesis `Token.Assumed` (18 decimals, supply below 2^61 * 10^9),
never an axiom.

# Internal review: NoxMachineBond

Internal code review. See `docs/audit-scope.md` for the scope of an
independent audit. The contracts have received no third-party audit.

## Scope

| Item | Value |
|---|---|
| Commit | `ebb52b99e3` (kernel-full main) for the first pass |
| Re-read | `82ef8a79f` (kernel-full main): `bond_admit.vy`, `bond_draw.vy`, `bond_state.vy` (draw weight, seats, the epoch record), `bond_exit.vy` (`requestExit`, `withdrawBond`), `bond_slash.vy` (`slashFor`), and the seat and prune functions of `NoxMachineBond.vy` |
| Files | `src/NoxMachineBond.vy`, `bond_state.vy`, `bond_admit.vy`, `bond_exit.vy`, `bond_slash.vy`, `bond_reward.vy`, `bond_draw.vy` (the quote path `bond_tpm.vy`, `bond_blake3.vy` and `NoxQuoteCheck.vy` has its own review) |
| Compiler | Vyper 0.4.3, `compiler.lock` |
| Specification | `formal/Formal/Nox/Bond.lean`, `BondLedger.lean`, `Reward.lean`, `DrawEpoch.lean`, `DrawCap.lean`; `docs/specification-bond.md` |
| Audit-scope questions | 1, 2, 5, 6, 7 |

## Method

Line by line read of every external function and the internal functions
they reach; each status transition checked (UNREGISTERED, ACTIVE,
EXITING, CLOSED, SLASHED); the reward index traced through every
distribute and harvest; the draw tree traced through every change of
weight; the registration read for what the quote binds. The re-read
traced every write to the draw tree and to the epoch record of a machine
against the reads a draw makes in the same epoch.

## Surface

| Function | Caller | Effect |
|---|---|---|
| `register(r, posture, quote, ...)` | the operator named in `r` | a machine quoted and bonded, with no list; owner and operator from `r` |
| `reattest(...)` | the operator | a new attestation and release |
| `topUpBond`, `warm` | owner or operator, anyone | more bond; warming bond joins the draw after 7 days |
| `requestExit`, `withdrawBond` | the owner | out of the draw from the next epoch; bond to credit after 21 days with nothing locked or owed |
| `claimRewards`, `withdrawCredit` | the owner, a credit holder | reward share to credit; credit sent |
| `proveEquivocation`, `proveContradiction` | anyone | the whole bond slashed: half to the prover, half to the active bond |
| `lock`, `unlock`, `slashFor`, `forfeit` | the paired lockers, slashers (settlement, registry, TPM challenge) and jury only | stake locks, slashes on verdicts, forfeited seats |
| `seat`, `unseat`, `settleOwing` | the jury; anyone for `settleOwing` | a seat reserved on the bond of the epoch start; what is free locked, the rest owed |
| `drawable`, `drawWeight`, `sample`, `drawCounts`, `prune` | views; anyone for `prune` | the draw as it stood when the epoch began; `prune` brings one machine to its weight now |

## Findings

Severity: High (funds lost or taken), Medium (funds locked or a rule
broken under a plausible condition), Low (a narrow condition or a cost),
Note (a property to state, no change).

### B1 (Medium, fixed) A registration can be taken by another owner

At `ebb52b99e3` anyone could send a registration seen in the mempool
under another owner, and the machine id was then spent for good (B5).
`register` now accepts only the operator the quote binds
(`bond_admit.vy`, `_r_not_operator`). In the tree since `9941cd2d0`,
the earliest commit in this checkout. Test:
`test_a_copied_registration_under_another_owner_is_refused`
(`tests/test_bond_register_sender.py`). The id can still be taken by
another path; see B10.

### B2 (Medium, fixed) An exit removes draw weight at once

At `ebb52b99e3` `requestExit` and a slash took the weight out of the
draw tree in the same transaction. Each word of the tree now holds the
value at the epoch start and the live value; a draw reads the epoch
start (`bond_draw.vy`, `_read`), and `drawable` reads the status and free
bond each machine had when the epoch began (`bond_state.vy`, `_touch`,
`_drawable`). A seat takes what is free now and records the rest as
owed. In the tree since `9941cd2d0`; see `NoxJury.md` J1. Tests:
`test_an_exit_after_the_seed_leaves_the_seats`,
`test_a_seat_reserves_the_bond_of_the_epoch_start`,
`test_a_lock_after_the_seed_leaves_a_debt_and_the_lost_seat_is_taken_whole`,
`test_many_writes_to_one_node_in_an_epoch_leave_its_reads_at_the_start`.

### B3 (Note) A slash costs the owner half when it proves first

The prover of an equivocation or contradiction gets half the bond. An
operator who equivocates and then proves it first, from an address its
owner controls, loses half rather than all. The threat model states the
prover share; the effective penalty for a self-proved lie is half the
bond. Test: `test_equivocation_and_contradiction_take_the_whole_bond`.

### B4 (Note) A statement ahead of the attestation count is a lie

`proveContradiction` slashes a signed statement whose attestation index
does not exist, as well as one that names another release. Honest
statements always name the current attestation (`settle_listings` holds
them to it), so an operator must never sign ahead of a reattestation.

### B5 (Note) A slashed or closed machine id is spent

A machine id that is SLASHED or CLOSED cannot register again, so its
history stays with it and a slash is final for that id. The endorsement
key moves on to a fresh id (B10, B13): a TPM whose machine was slashed or
closed may register again under that id, with a new bond.

### B6 (Note) Rewards never pay more than was set aside

`_distribute` raises the index by the floor of pot times ACC over the
active bond and sets aside the ceiling of what that index owes, which is
at most the pot; the rest stays undistributed for the next call. With no
active bond the pot is burned with `burn` on the token (review T1);
no treasury is named. Debts round up, so a harvest never
takes more than was set aside (`Reward.lean`, `pending_le_owed`; the
halmos slash checks are carried by these theorems,
`tests/test_carried_checks.py`). Tests: `tests/test_bond_reward.py`,
`tests/test_bond_invariant.py`,
`test_a_slash_with_no_other_active_bond_burns_the_pot`.

### B7 (Note) Paired callers only

`lock`, `unlock`, `slashFor` and `forfeit` check that the caller is a
locker, a slasher or the jury fixed at construction. The TPM challenge
is a slasher and nothing else. `unlock` on a slashed machine returns
without effect, so a client can close its records after a slash.
`forfeit` takes the locked part of a seat and records the rest as debt.
Tests: `test_only_lockers_lock_and_slash_and_only_the_jury_forfeits`,
`test_the_bond_admits_with_no_list_and_its_challenge_slashes`,
`test_only_the_jury_seats_and_unseats`.

### B8 (Note) No list admits a machine

Enrolment roots were removed in `37f68c87c`. Any key that signs a quote
the quote check accepts registers a machine. That the attestation key
lives in a TPM whose endorsement key hashes to `ekHash` is not checked
on chain. It is checked off chain by the jurors of a TPM challenge, who
run TPM2_MakeCredential to the endorsement key and the name of the
attestation key, and check the endorsement certificate against pinned
vendor roots. A machine found not genuine, or silent, is slashed through
`slashFor`, half to the challenger. Once a day `audit` draws one machine
by draw weight and challenges it at no fee. See `NoxTpmChallenge.md`.
The per-machine draw cap of J2 therefore bounds a party only for the
machines that have been challenged; against fakes not yet challenged,
jury security rests on an honest majority of bonded stake.

### B9 (Note) Admission checks

A registration needs the operator as sender, a release that counts
(genesis within 180 days, or reproduced in the registry), a posture with
confined DMA, room under the cap, a solvent bond, and a quote from the
pinned quote check. Tests:
`test_genesis_releases_count_for_180_days_only`,
`test_a_release_outside_genesis_needs_the_registry`,
`test_a_posture_without_confined_dma_is_refused`, `test_the_cap_holds`,
`test_a_balance_that_moves_without_a_transfer_stops_new_bonds`,
`test_the_bond_takes_only_the_pinned_quote_check`,
`test_a_machine_registers_and_every_refusal_holds`.

### B10 (Medium, fixed) A fake could take the machine id of a real TPM for good

The machine id is the hash of `ekHash`, and `ekHash` is a field of the
registration that nothing on chain ties to the attestation key. With no
enrolment list, anyone may register any `ekHash` with a software key,
as the operator of that registration, so the operator check of B1 does
not stop it. A watcher who sees a real registration pending can send
its own first, with the same `ekHash` and its own key, operator and
quote. The real one then reverts "already registered". A TPM challenge
finds the fake not genuine and slashes it, which leaves the id SLASHED,
and B5 then keeps the real TPM out for good. The cost to the attacker is
the minimum bond, and half of it comes back if the attacker is the
challenger of its own fake. An endorsement key hash is not secret once a
machine has tried to register. No test covers it.

Fixed: a `slashFor` from the TPM challenge counts a not-genuine verdict
against the endorsement key hash, and the key then registers under
`keccak256(abi_encode(MACHINE_TAG, ekHash, n))` (`bond_admit._machine_id`,
`machineIdOf`). The fake id stays SLASHED, so nothing recorded under it
comes back. One key still holds one live id. B13 extends the move to
every slash and every close. Each round costs a griefer half the minimum
bond and a jury fee, and the real owner may be the challenger who takes
the other half. Tests: `test_a_fake_found_not_genuine_frees_the_key_for_its_tpm`,
`test_any_other_slash_keeps_the_id_closed`,
`test_the_first_id_is_the_hash_of_the_key_hash_alone`.

### B11 (High, fixed) A machine was recorded as lost once a cycle

The bond side of NoxJury J9: `_sync` recorded a loss of draw weight every
time the weight of a machine fell to zero, so one machine that lost and
retook its weight counted as many machines gone. `_sync` now records a
machine once an epoch (`downAt`). See [NoxJury.md](NoxJury.md), J9, for
the effect, the bound that remains and the tests.

### B12 (Medium, fixed) A stranger could keep a new machine out of the draw

Found by the independent review of the TPM challenge. `topUpBond` took
NOX from anyone for any active machine, and a top up restarts the warmup
of all the bond of the machine still warming. A stranger who added one
wei to each new machine every six days kept every one of them without
draw weight: at the start no jury formed, so no challenge and no audit
was taken; later a party that held the draw kept every entrant off it.
The cost was one wei and gas a machine a week.

`topUpBond` is now sent by the owner or the operator of the machine only
(`"not owner"`), and bond whose warmup has passed is warmed by the top up
before the new bond starts its own (`bond_state._weigh_in`), so new bond
never delays bond that is due. An owner who tops up before the warmup
ends still restarts it for its own machine. The Solidity reference holds
both rules. Tests: `test_a_stranger_cannot_top_up_and_the_machines_warm`,
`test_the_owner_and_the_operator_top_up`,
`test_a_top_up_before_the_warmup_ends_restarts_it_for_its_owner`,
`test_a_top_up_after_the_warmup_warms_the_old_bond_and_waits_on_its_own`
(`tests/test_bond_topup_warmup.py`), and
`test_onlyTheOwnerOrTheOperatorTopsUp` (`BondExit.t.sol`).

### B13 (Medium, fixed) A fake kept the key of a real TPM by leaving its own way

Found by the independent review of the TPM challenge. B10 moved the key
only when a TPM jury slashed the fake. A fake that proved its own
equivocation, before or during a challenge, ended SLASHED with no bond,
took half of it back as the prover, and the verdict found nothing to
slash: the key never moved and no later challenge could be opened
(`"no bond"`). A fake that asked to exit at registration withdrew its
whole bond on day 21; a challenge opened late had its verdict after
that, with the same end at no cost.

Every slash and every `withdrawBond` now moves the key to a fresh id
(`bond_state._free_key`), and `withdrawBond` is refused while the TPM
challenge holds an open challenge of the machine (`"challenged"`), so the
verdict finds the bond. A machine that exits honestly can register its TPM
again under a fresh id. What remains: a fake that slashes itself keeps
half its bond and the challenger is paid nothing; anyone who pays the
jury fee can hold the withdrawal of a machine until the verdict; and the
owner of a fake can take each fresh id first, at half a bond a round, as
B10 states. Tests: `test_a_fake_that_slashes_itself_frees_the_key`,
`test_a_fake_that_slashes_itself_under_a_challenge_frees_the_key`,
`test_a_challenged_fake_cannot_leave_before_its_verdict`,
`test_a_fake_that_leaves_unchallenged_frees_the_key`,
`test_a_machine_that_left_registers_its_tpm_again`,
`test_a_withdrawal_with_no_challenge_open_is_not_held`
(`tests/test_tpm_key_moves.py`, on the real bond, jury and TPM challenge),
and `test_any_slash_moves_the_key_and_keeps_the_id_closed`
(`tests/test_bond_ek_generation.py`).

## Open

- None in this review that needs a contract change.

## Residual assumptions

- The quote check accepts only what the kernel definition accepts (its
  own review).
- $NOX transfers move the exact amount.
- A majority of bonded stake is genuine machines with honest jurors, so
  a TPM challenge decides on the evidence (B8, `NoxTpmChallenge.md`).

# Internal review of NoxMachineBond: registration, exits, slashes and rewards

This page holds the severity scale and findings B1 to B9.

## Findings

Severity: High (funds lost or taken), Medium (funds locked or a rule
broken under a plausible condition), Low (a narrow condition or a cost),
Note (a property to state, no change).

### B1 (Medium, fixed) A registration can be taken by another owner

At the first pass anyone could send a registration seen in the mempool
under another owner, and the machine id was then spent for good (B5).
`register` now accepts only the operator the quote binds
(`bond_admit.vy`, `_r_not_operator`).
Test:
`test_a_copied_registration_under_another_owner_is_refused`
(`tests/test_bond_register_sender.py`). The id can still be taken by
another path; see B10.

### B2 (Medium, fixed) An exit removes draw weight at once

At the first pass `requestExit` and a slash took the weight out of the
draw tree in the same transaction. Each word of the tree now holds the
value at the epoch start and the live value; a draw reads the epoch
start (`bond_draw.vy`, `_read`), and `drawable` reads the status and free
bond each machine had when the epoch began (`bond_state.vy`, `_touch`,
`_drawable`). A seat takes what is free now and records the rest as
owed. See `NoxJury.md` J1. Tests:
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

Enrolment roots were removed. Any key that signs a quote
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

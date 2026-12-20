# Internal review of NoxMachineBond: TPM identity and the draw

This page holds findings B10 to B13. The severity scale is on
[the first findings page](NoxMachineBond-findings-bond.md#findings).

## B10 (Medium, fixed) A fake could take the machine id of a real TPM for good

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

## B11 (High, fixed) A machine was recorded as lost once a cycle

The bond side of NoxJury J9: `_sync` recorded a loss of draw weight every
time the weight of a machine fell to zero, so one machine that lost and
retook its weight counted as many machines gone. `_sync` now records a
machine once an epoch (`downAt`). See [NoxJury.md](NoxJury.md), J9, for
the effect, the bound that remains and the tests.

## B12 (Medium, fixed) A stranger could keep a new machine out of the draw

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

## B13 (Medium, fixed) A fake kept the key of a real TPM by leaving its own way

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

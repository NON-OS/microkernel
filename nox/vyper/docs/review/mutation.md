# Mutation runs over the money modules

Each run changes one operator or literal of a source at a time with
`nox/vyper/tools/mutate.py`, compiles every contract that imports it, and
runs the named test files until one fails. A mutant that does not compile
is invalid; one whose bytecode, without metadata, equals that of the
unmutated source is equivalent (dead code). Neither counts as caught.
The changes: each comparison flipped (`<` and `<=`, `>` and `>=`, `==`
and `!=`), `+` and `-` swapped, `//` turned into `*`, each integer literal
raised by one, `and` and `or` swapped, a `not` dropped.

Run on 2026-12-14 with Vyper 0.4.3 and titanoboa 0.2.8, from `nox/vyper`:

| Source | Compiled | Tests | Mutants | Invalid | Equivalent | Caught |
|---|---|---|---:|---:|---:|---:|
| `src/fee_split.vy` | NoxWorkSettlement, NoxChunkEscrow, ledger harness | `test_fee_split.py`, `test_ledger.py` | 10 | 0 | 1 | 9 of 9 |
| `src/settle_ledger.vy` | NoxWorkSettlement, NoxChunkEscrow, ledger harness | `test_ledger.py`, `test_escrow.py`, `test_ledger_invariant.py` | 37 | 4 | 0 | 33 of 33 |
| `src/escrow_chunk.vy` | NoxChunkEscrow | `test_escrow.py`, `test_escrow_invariant.py` | 12 | 0 | 0 | 11 of 12 |
| `src/eip712_sig.vy` | NoxWorkSettlement, eip712 harness | `test_eip712_bounds.py`, `test_channels.py`, `test_domain_views.py` | 17 | 4 | 1 | 12 of 12 |
| `src/bond_reward.vy` | NoxMachineBond, bond reward harness | `test_bond_reward.py`, `test_bond.py`, `test_bond_invariant.py` | 31 | 0 | 0 | 29 of 31 |
| `src/bond_exit.vy` | NoxMachineBond | `test_bond.py`, `test_bond_calls.py`, `test_bond_topup_warmup.py`, `test_bond_seat.py`, `test_bond_invariant.py`, `test_bond_exit_edges.py` | 29 | 0 | 0 | 29 of 29 |
| `src/bond_slash.vy` | NoxMachineBond | `test_bond.py`, `test_bond_calls.py`, `test_bond_seat.py`, `test_tpm_challenge.py`, `test_bond_invariant.py`, `test_jury.py`, `test_jury_calls.py`, `test_jury_epoch.py`, `test_jury_minimum.py`, `test_jury_step.py`, `test_bond_signature_edges.py`, `test_bond_slash_edges.py`, `test_bond_seat_edges.py` | 105 | 6 | 0 | 96 of 99 |
| `src/channel_vouchers.vy` | NoxWorkSettlement | `test_channels.py` | 1 | 1 | 0 | none valid |

The equivalent and surviving mutants, each read by hand:

| Mutant | Why no test can fail on it |
|---|---|
| `fee_split.vy:29`, `//` to `*` in `fee_of` | no contract calls `fee_of`; the bytecode is unchanged |
| `eip712_sig.vy:34`, `Bytes[65]` to `Bytes[66]` | an internal bound every caller already meets; the bytecode is unchanged |
| `escrow_chunk.vy:40`, `<=` to `<` in `_root` | the two branches differ only when the node and its sibling differ; when equal both hash the same 64 bytes |
| `bond_reward.vy:65`, `accrued <= debt` to `<` | at equality both branches give 0 |
| `bond_reward.vy:75`, the debt of an inactive machine 0 to 1 | an inactive machine has nothing pending whatever its debt, and the one way into ACTIVE, `src/bond_admit.vy`, rebases the debt right after |
| `bond_slash.vy:59`, `Bytes[96]` to `Bytes[97]` in `_signed` | an internal bound every caller already meets: each external entry takes `Bytes[96]` |
| `bond_slash.vy:154`, `m.bond > m.locked` to `>=` | at equality the free bond is 0 either way |
| `bond_slash.vy:264`, the share with no winners 0 to 1 | with no winners the share is multiplied by 0 and credited to no one |

The first pass left forty eight more mutants alive. Each now fails a test added for
it:

| Mutant | Test |
|---|---|
| `eip712_sig.vy:22`, `HALF_N` raised by one | `test_s_one_over_half_the_order_is_refused` |
| `eip712_sig.vy:41`, `s > HALF_N` to `>=` | `test_s_at_half_the_order_is_taken` |
| `escrow_chunk.vy:24`, `MAX_DEPTH` 40 to 41 | `test_a_proof_of_forty_levels_is_taken_and_of_forty_one_refused` |
| `escrow_chunk.vy:69`, `i * CHUNK < content_len` to `<=` | `test_the_chunk_index_ends_at_a_whole_chunk` |
| `settle_ledger.vy:59`, `cap_start <= cap_ceiling >> d` to `<` | `test_the_cap_at_a_doubling_that_meets_the_ceiling_halved` |
| `settle_ledger.vy:132`, `p.fee == 0` to `== 1` | `test_a_fee_of_a_few_wei_is_pooled_to_the_wei` |
| `bond_reward.vy:22`, `ACC` to `11**18` or `10**19` | `test_a_wei_over_a_bond_past_the_scale_is_carried` |
| `bond_reward.vy:54`, `d - 1` to `d - 2` in `_ceil_div` | `test_the_set_aside_rounds_up_from_a_remainder_of_one` |
| `bond_reward.vy:84`, `due != 0` to `== 0` or `!= 1` | `test_a_harvest_pays_each_share_to_the_wei` |
| `bond_reward.vy:95`, `pot != 0` to `!= 1` | `test_a_pot_of_one_wei_with_no_active_bond_is_burned` |
| `bond_exit.vy:69`, the bond `BondChanged` logs on a top up | `test_a_top_up_logs_the_bond_it_leaves` |
| `bond_exit.vy:84`, `w != 0` to `== 0` or `!= 1` | `test_a_warm_with_nothing_warming_is_refused` |
| `bond_exit.vy:136`, `held == empty(address)` to `!=` | `test_an_open_tpm_challenge_holds_the_withdrawal_and_its_end_frees_it` |
| `bond_exit.vy:138`, the bond of a closed machine 0 to 1 | `test_a_closed_machine_keeps_no_bond_and_no_credit_twice` |
| `bond_exit.vy:169`, `amount != 0` to `== 0` or `!= 1` | `test_a_closed_machine_keeps_no_bond_and_no_credit_twice` |
| `bond_slash.vy:32` and `:68`, `HALF_N` raised by one, `t > HALF_N` to `>=` | `test_s_one_over_half_the_order_is_refused`, `test_s_at_half_the_order_is_taken` |
| `bond_slash.vy:63` and `:68`, `or` to `and` | `test_a_short_signature_is_refused_not_reverted`, `test_a_machine_no_one_registered_has_no_signer`, `test_the_high_s_twin_of_a_good_signature_is_refused` |
| `bond_slash.vy:79`, `:88`, `:96`, the slash state and its log | `test_an_equivocation_logs_reason_one_and_leaves_nothing` |
| `bond_slash.vy:198`, `:219`, `:238`, the reason each path logs | `test_an_equivocation_logs_reason_one_and_leaves_nothing`, `test_a_contradiction_logs_reason_two`, `test_a_slash_for_a_verdict_logs_reason_three_and_only_once` |
| `bond_slash.vy:217` and `:218`, which attestation is a lie | `test_the_next_attestation_is_not_made_even_with_an_empty_release`, `test_a_made_attestation_named_with_another_release_is_a_lie` |
| `bond_slash.vy:110`, `:116`, `:132`, `:262`, a forfeit of one wei | `test_a_forfeit_of_one_wei_is_taken_and_credited` |
| `bond_slash.vy:125`, the status test of a lost seat | `test_an_exiting_machine_loses_its_seat` |
| `bond_slash.vy:133` and `:160`, a cut of nothing | `test_a_seat_owed_whole_is_forfeit_as_debt_with_no_cut`, `test_a_top_up_short_of_the_owed_pays_only_itself` |
| `bond_slash.vy:137`, `held + taken` to `-` | `test_a_forfeit_takes_debt_from_free_bond_the_same_call` |
| `bond_slash.vy:147` and `:263`, what a slashed machine gives | `test_a_slashed_loser_gives_nothing` |
| `bond_slash.vy:150`, owed or debt of one wei | `test_an_owed_wei_is_paid_and_a_debt_wei_taken` |
| `bond_slash.vy:155`, `:157`, `:283`, settling from a top up | `test_settle_pays_the_owed_then_takes_debt_from_a_top_up`, `test_a_top_up_short_of_the_owed_pays_only_itself` |
| `bond_slash.vy:243`, the bound of five on losers and winners | `test_six_losers_or_winners_are_past_the_bound` |

The tool itself is held by `tests/test_mutate.py`; 9 of 9 changes to the
tool by hand fail it.

The fuzzed accounting of `tests/test_bond_reward.py` missed the harvest
survivors: a harvest that never pays leaves its share set aside, and every
token still balances. The added tests check each share to the wei.

Most `bond_slash.vy` survivors sat on paths the tests reach only through
the jury: a top up between a seat and its forfeit, a wei owed or in debt,
and the log of each slash reason. Three more, at `bond_slash.vy:265` and
`:266`, fall to the jury files once they join the run.

Open: the other modules of the set.

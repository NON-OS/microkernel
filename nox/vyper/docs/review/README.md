# Internal reviews of the NOX set

Internal reviews of the contracts, first written and checked again before this tree was published. Each
review states in its Scope which files were read in which pass.
See [audit scope](../audit-scope.md) for the scope of an independent audit.

The counts are the findings still open, by severity. A fixed finding
keeps its number and names the commit and the test that close it.

| Contract | Review | High | Medium | Low | Fixed since the first pass |
|---|---|---:|---:|---:|---|
| NoxV4Openings, NoxV4Verifier | [NoxV4Verifier.md](NoxV4Verifier.md) | 0 | 0 | 0 | |
| NoxQuoteCheck | [NoxQuoteCheck.md](NoxQuoteCheck.md) | 0 | 0 | 1 | |
| NoxMachineBond | [NoxMachineBond.md](NoxMachineBond.md) | 0 | 0 | 0 | B1, B2, B10, B11, B12, B13 |
| NoxWorkSettlement | [NoxWorkSettlement.md](NoxWorkSettlement.md) | 0 | 0 | 2 | W4 |
| NoxJury | [NoxJury.md](NoxJury.md) | 0 | 0 | 0 | J1, J2, J9, J10 |
| NoxReleaseRegistry | [NoxReleaseRegistry.md](NoxReleaseRegistry.md) | 0 | 0 | 0 | R1 |
| NoxProofBounty | [NoxProofBounty.md](NoxProofBounty.md) | 0 | 0 | 1 | |
| NoxDepositForwarder, NoxChunkEscrow | [NoxChunkEscrow.md](NoxChunkEscrow.md) | 0 | 0 | 4 | |
| NoxListingRegistry | [NoxListingRegistry.md](NoxListingRegistry.md) | 0 | 0 | 1 | |
| NoxProofAnchor | [NoxProofAnchor.md](NoxProofAnchor.md) | 0 | 0 | 0 | |
| NoxTpmChallenge | [NoxTpmChallenge.md](NoxTpmChallenge.md) | 0 | 0 | 5 | T8, T12; new in the second pass |
| NoxShieldPool | [NoxShieldPool.md](NoxShieldPool.md) | 0 | 3 | 5 | S1, S9; not one of the thirteen deployed |

## Fixed since the first pass

| Finding | What | Fix | Test |
|---|---|---|---|
| NoxJury J1, NoxMachineBond B2 | an exit removed draw weight after the seed was public | the draw reads the tree of the epoch start, in the reference too | `test_an_exit_after_the_seed_leaves_the_seats` |
| NoxMachineBond B1 | anyone could send a registration under another owner | `register` from the operator only | `test_a_copied_registration_under_another_owner_is_refused` |
| NoxReleaseRegistry R1 | repeated challenges kept a release suspended while juries failed | a claim counts until refuted; a failed jury burns the fee; one jury at a time | `test_repeated_challenges_keep_the_machines_active_and_each_costs_its_fee` |
| NoxJury J2, NoxWorkSettlement W4 | a draw that could not seat five failed, and a failed order jury refunded the buyer | jury minimum of 25, drawable floor of 11, no owner | `test_settlement_starts_no_jury_work_while_short` |
| NoxMachineBond B10, NoxTpmChallenge T8 | a fake under the `ekHash` of a real TPM, once slashed, spent the id for good | the bond moves the key to a fresh id on a not-genuine verdict | `test_a_fake_found_not_genuine_frees_the_key_for_its_tpm` |
| NoxMachineBond B12 | a stranger restarted the warmup of any new machine with one wei and kept it out of the draw | `topUpBond` from the owner or operator only; due bond is warmed first | `test_a_stranger_cannot_top_up_and_the_machines_warm` |
| NoxJury J9, NoxMachineBond B11 | one machine that lost and retook its draw weight counted as many machines gone, and could close the jury minimum and fail every draw of an epoch | the bond records a machine once an epoch (`downAt`) | `test_cycles_of_one_machine_lower_the_count_by_one` |
| NoxTpmChallenge T12 | a split panel, two jurors on not genuine against two on genuine, slashed the machine | a slash needs three jurors who voted not genuine; a panel that reaches neither burns the fee | `test_a_split_panel_slashes_nobody_and_burns_the_fee` |
| NoxMachineBond B13, NoxTpmChallenge T4 | a fake that slashed itself or left before its verdict kept the key of a real TPM | every slash and every withdrawal moves the key; no withdrawal while a challenge is open | `test_a_challenged_fake_cannot_leave_before_its_verdict` |
| NoxShieldPool S1 | an ETH credit to a wallet that writes on receive could never be claimed | `claim` passes 100,000 gas | `test_a_credit_to_a_wallet_that_writes_on_receive_is_claimed` |
| NoxJury J10, NoxTpmChallenge T1 | the builder of the draw block, or of the audit seed block, tried hashes and seated its own jurors or picked the audited machine | the seed is the RANDAO mix of the block, proved by its header (`block_mix.vy`); the hash only after 128 blocks with no proof | `test_the_builder_grinds_the_hash_and_the_mix_seats_the_jury` |

## Open before deployment

| Finding | What | Needs |
|---|---|---|
| NoxJury J10, NoxTpmChallenge T1 | with no proof for 128 blocks the hash seeds the draw, and its builder picks it | a stated assumption: some party draws or audits with a proof in time ([the audit seed](tpm-audit-seed.md)) |
| NoxTpmChallenge T2 | a genuine machine offline for the whole answer window loses its bond | the retries are in `userland/nsh_ek/src/juror.rs`; the transport between juror and machine, and an OS component that drives the check |
| NoxTpmChallenge T7, NoxMachineBond B8 | the per-machine cap holds only against fakes that have been challenged | a stated assumption: an honest majority of bonded stake |
| NoxMachineBond B13 | a fake that slashes itself keeps half its bond and the challenger is paid nothing; anyone who pays the jury fee can hold a withdrawal until the verdict | a stated trade: the key moves and the hold ends with the verdict |
| NoxV4Verifier | the composition, DEEP and FRI arithmetic not re-derived in this pass | the independent audit |

## Mutation runs

[mutation.md](mutation.md): each operator and literal of the money modules
changed one at a time, and the test that fails on each.

## Not yet reviewed

- None. NoxShieldPool was reviewed after the first pass; no verifier of
  its statement exists in the tree, so it cannot be deployed from it.

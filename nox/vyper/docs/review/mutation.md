# Mutation runs over the money modules

Each run changes one operator or literal of a source at a time with
`nox/vyper/tools/mutate.py`, compiles every contract that imports it, and
runs the named test files until one fails. A mutant that does not compile
is invalid; one whose bytecode, without metadata, equals that of the
unmutated source is equivalent (dead code). Neither counts as caught.
The changes: each comparison flipped (`<` and `<=`, `>` and `>=`, `==`
and `!=`), `+` and `-` swapped, `//` turned into `*`, each integer literal
raised by one, `and` and `or` swapped, a `not` dropped.

Run on 2026-12-14 and 2026-12-15 with Vyper 0.4.3 and titanoboa 0.2.8, from `nox/vyper`:

| Source | Compiled | Tests | Mutants | Invalid | Equivalent | Caught |
|---|---|---|---:|---:|---:|---:|
| `src/fee_split.vy` | NoxWorkSettlement, NoxChunkEscrow, ledger harness | `test_fee_split.py`, `test_ledger.py` | 10 | 0 | 1 | 9 of 9 |
| `src/settle_ledger.vy` | NoxWorkSettlement, NoxChunkEscrow, ledger harness | `test_ledger.py`, `test_escrow.py`, `test_ledger_invariant.py` | 37 | 4 | 0 | 33 of 33 |
| `src/escrow_chunk.vy` | NoxChunkEscrow | `test_escrow.py`, `test_escrow_invariant.py` | 12 | 0 | 0 | 11 of 12 |
| `src/eip712_sig.vy` | NoxWorkSettlement, eip712 harness | `test_eip712_bounds.py`, `test_channels.py`, `test_domain_views.py` | 17 | 4 | 1 | 12 of 12 |
| `src/bond_reward.vy` | NoxMachineBond, bond reward harness | `test_bond_reward.py`, `test_bond.py`, `test_bond_invariant.py` | 31 | 0 | 0 | 29 of 31 |
| `src/bond_exit.vy` | NoxMachineBond | `test_bond.py`, `test_bond_calls.py`, `test_bond_topup_warmup.py`, `test_bond_seat.py`, `test_bond_invariant.py`, `test_bond_exit_edges.py` | 29 | 0 | 0 | 29 of 29 |
| `src/bond_slash.vy` | NoxMachineBond | `test_bond.py`, `test_bond_calls.py`, `test_bond_seat.py`, `test_tpm_challenge.py`, `test_bond_invariant.py`, `test_jury.py`, `test_jury_calls.py`, `test_jury_epoch.py`, `test_jury_minimum.py`, `test_jury_step.py`, `test_bond_signature_edges.py`, `test_bond_slash_edges.py`, `test_bond_seat_edges.py` | 105 | 6 | 0 | 96 of 99 |
| `src/bond_admit.vy` | NoxMachineBond | `test_bond.py`, `test_bond_calls.py`, `test_bond_seat.py`, `test_bond_invariant.py`, `test_bond_topup_warmup.py`, `test_bond_tpm.py`, `test_bond_register_sender.py`, `test_bond_ek_generation.py`, `test_bond_admit_edges.py` | 30 | 3 | 0 | 26 of 27 |
| `src/bond_tpm.vy` | NoxQuoteCheck | `test_bond_tpm.py`, `test_bond.py`, `test_bond_blake3.py`, `test_tpm_key_moves.py`, `test_tpm_split_panel.py`, `test_tpm_audit_world.py`, `test_deploy_privilege.py` | 88 | 3 | 0 | 85 of 85 |
| `src/block_mix.vy` | NoxJury, NoxTpmChallenge | `test_block_mix.py`, `test_block_mix_edges.py`, `test_tpm_audit.py` | 71 | 0 | 0 | 64 of 71 |
| `src/bond_state.vy` | NoxMachineBond | `test_bond.py`, `test_bond_calls.py`, `test_bond_seat.py`, `test_bond_topup_warmup.py`, `test_bond_reward.py`, `test_bond_draw.py`, `test_bond_tpm.py`, `test_tpm_challenge.py`, `test_bond_register_sender.py`, `test_bond_ek_generation.py`, `test_bond_seat_record.py`, the `test_bond_*_edges.py` files, the jury count and panel files | 198 | 32 | 4 | 155 of 162 |
| `src/bond_draw.vy` | NoxMachineBond | `test_bond_draw.py`, `test_bond_draw_edges.py`, `test_bond.py`, `test_bond_calls.py`, `test_bond_seat.py`, `test_bond_topup_warmup.py`, `test_bond_seat_edges.py`, `test_bond_slash_edges.py`, `test_bond_exit_edges.py`, `test_jury.py`, `test_jury_calls.py`, the jury count and panel files | 102 | 22 | 12 | 62 of 68 |
| `src/bond_blake3.vy` | NoxQuoteCheck | `test_bond_blake3.py`, `test_bond_tpm.py` | 391 | 160 | 16 | 209 of 215 |
| `src/NoxMachineBond.vy` | NoxMachineBond | the bond files, `test_bond_state_edges.py`, `test_bond_seat_record.py`, `test_bond_draw_edges.py`, `test_tpm_challenge.py`, `test_jury_count.py`, `test_jury_panel_edges.py` | 32 | 2 | 2 | 28 of 28 |
| `src/NoxWorkSettlement.vy` | NoxWorkSettlement | the settlement files | 5 | 0 | 2 | 2 of 3 |
| `src/NoxChunkEscrow.vy` | NoxChunkEscrow | `test_escrow.py`, `test_escrow_pins.py`, `test_escrow_invariant.py`, `test_escrow_edges.py` | 73 | 4 | 5 | 63 of 64 |
| `src/NoxDepositForwarder.vy` | NoxDepositForwarder | `test_escrow.py`, `test_autonomy.py`, `test_deploy_privilege.py` | 2 | 0 | 0 | 2 of 2 |
| `src/NoxJury.vy` | NoxJury | the jury files, `test_disputes.py` | 3 | 1 | 0 | 2 of 2 |
| `src/NoxProofBounty.vy` | NoxProofBounty | `test_bounty.py`, `test_proof_edges.py`, `test_differential_bounty.py` | 35 | 8 | 0 | 27 of 27 |
| `src/NoxProofAnchor.vy` | NoxProofAnchor | `test_proof_anchor.py` | 5 | 0 | 0 | 5 of 5 |
| `src/NoxQuoteCheck.vy` | NoxQuoteCheck | `test_bond_tpm.py`, `test_bond_blake3.py`, `test_bond.py` | 14 | 1 | 1 | 12 of 12 |
| `src/NoxReleaseRegistry.vy` | NoxReleaseRegistry | the registry files, `test_proof_anchor.py` | 5 | 0 | 0 | 5 of 5 |
| `src/NoxListingRegistry.vy` | NoxListingRegistry | `test_listing_registry.py`, `test_listing_edges.py`, `test_listing_invariant.py`, `test_orders.py` | 18 | 2 | 2 | 13 of 14 |
| `src/NoxTpmChallenge.vy` | NoxTpmChallenge | `test_tpm_challenge.py`, `test_tpm_edges.py`, `test_tpm_audit.py`, `test_tpm_key_moves.py` | 5 | 0 | 0 | 5 of 5 |
| `src/v4_header.vy` | v4 header harness, NoxV4Verifier | `test_v4_header.py` | 28 | 3 | 0 | 21 of 25 |
| `src/v4_transcript.vy` | v4 transcript harness, NoxV4Openings | `test_v4_transcript.py`, then compose, DEEP and verifier | 109 | 21 | 2 | 79 of 86 |
| `src/v4_decode.vy` | v4 decode harness, NoxV4Openings, NoxV4Verifier | `test_v4_decode.py`, then compose, DEEP and verifier | 163 | 20 | 0 | 100 of 143 |
| `src/v4_fri.vy` | v4 FRI harness, NoxV4Openings | `test_v4_fri.py`, then compose, DEEP and verifier | 156 | 49 | 0 | 107 of 107 |
| `src/v4_trees.vy` | v4 trees harness, NoxV4Openings | `test_v4_trees.py`, then compose, DEEP and verifier | 47 | 3 | 0 | 44 of 44 |
| `src/v4_merkle.vy` | v4 trees harness, NoxV4Openings | `test_v4_trees.py`, `test_v4_fri.py`, `test_v4_verifier.py` | 78 | 5 | 5 | 68 of 68 |
| `src/v4_program.vy` | v4 compose harness, NoxV4Verifier | `test_v4_compose.py`, `test_v4_verifier.py` | 114 | 6 | 0 | 102 of 108 |
| `src/v4_compose.vy` | v4 compose harness, NoxV4Verifier | `test_v4_compose.py`, `test_v4_verifier.py` | 80 | 29 | 0 | 50 of 51 |
| `src/v4_deep.vy` | v4 DEEP harness, NoxV4Verifier | `test_v4_deep.py`, `test_v4_verifier.py` | 173 | 59 | 0 | 109 of 114 |
| `src/NoxV4Openings.vy` | NoxV4Openings | `test_v4_verifier.py` | 8 | 2 | 0 | 6 of 6 |
| `src/NoxV4Verifier.vy` | NoxV4Verifier | `test_v4_verifier.py` | 28 | 5 | 1 | 21 of 22 |
| `src/nox_flow.vy` | NoxWorkSettlement, NoxMachineBond, NoxChunkEscrow | `test_ledger.py`, `test_escrow.py`, `test_bounty.py`, `test_bond.py`, `test_orders.py`, `test_pool_edges.py` | 13 | 0 | 0 | 13 of 13 |
| `src/settle_pools.vy` | NoxWorkSettlement, NoxChunkEscrow | `test_ledger.py`, `test_escrow.py`, `test_bounty.py`, `test_ledger_invariant.py`, `test_market_invariant.py`, `test_orders.py`, `test_pool_edges.py` | 28 | 0 | 0 | 28 of 28 |
| `src/settle_channels.vy` | NoxWorkSettlement | `test_channels.py`, `test_domain_views.py`, `test_market_invariant.py`, `test_channel_edges.py` | 46 | 2 | 0 | 43 of 44 |
| `src/settle_orders.vy` | NoxWorkSettlement | `test_orders.py`, `test_disputes.py`, `test_market_invariant.py`, `test_order_edges.py` | 25 | 0 | 0 | 24 of 25 |
| `src/settle_listings.vy` | NoxWorkSettlement | `test_orders.py`, `test_listing_invariant.py`, `test_listing_registry.py`, `test_disputes.py`, `test_market_invariant.py`, `test_channels.py`, `test_listing_edges.py` | 43 | 2 | 1 | 40 of 40 |
| `src/settle_bounties.vy` | NoxWorkSettlement | `test_bounty.py`, `test_bounty_invariant.py`, `test_differential_bounty.py`, `test_disputes.py`, `test_settle_bounty_edges.py` | 40 | 2 | 0 | 36 of 38 |
| `src/settle_bounty_close.vy` | NoxWorkSettlement | `test_bounty.py`, `test_bounty_invariant.py`, `test_differential_bounty.py`, `test_disputes.py`, `test_settle_bounty_edges.py` | 25 | 3 | 0 | 22 of 22 |
| `src/settle_disputes.vy` | NoxWorkSettlement | `test_disputes.py`, `test_differential_jury.py`, `test_bounty.py`, `test_orders.py`, `test_market_invariant.py`, `test_dispute_edges.py` | 45 | 1 | 0 | 40 of 44 |
| `src/settle_channel_views.vy` | NoxWorkSettlement | `test_channels.py`, `test_domain_views.py` | 0 | 0 | 0 | no operator to change |
| `src/registry_anchors.vy` | NoxReleaseRegistry | `test_registry.py`, `test_registry_challenge.py`, `test_registry_rechallenge.py`, `test_proof_anchor.py` | 29 | 0 | 0 | 29 of 29 |
| `src/registry_challenges.vy` | NoxReleaseRegistry | `test_registry.py`, `test_registry_challenge.py`, `test_registry_rechallenge.py`, `test_proof_anchor.py` | 29 | 0 | 0 | 29 of 29 |
| `src/registry_state.vy` | NoxReleaseRegistry | `test_registry.py`, `test_registry_challenge.py`, `test_registry_rechallenge.py`, `test_proof_anchor.py` | 23 | 1 | 0 | 22 of 22 |
| `src/jury_votes.vy` | NoxJury | `test_jury.py`, `test_jury_calls.py`, `test_jury_epoch.py`, `test_jury_minimum.py`, `test_jury_step.py`, `test_jury_count_cycles.py`, `test_differential_jury.py`, `test_disputes.py`, `test_jury_edges.py` | 14 | 2 | 0 | 12 of 12 |
| `src/jury_seats.vy` | NoxJury | `test_jury.py`, `test_jury_calls.py`, `test_jury_epoch.py`, `test_jury_minimum.py`, `test_jury_step.py`, `test_jury_count_cycles.py`, `test_differential_jury.py`, `test_disputes.py`, `test_jury_edges.py` | 50 | 18 | 1 | 30 of 31 |
| `src/jury_appeal.vy` | NoxJury | `test_jury.py`, `test_jury_calls.py`, `test_jury_epoch.py`, `test_jury_minimum.py`, `test_jury_step.py`, `test_jury_count_cycles.py`, `test_differential_jury.py`, `test_disputes.py`, `test_jury_edges.py` | 10 | 0 | 0 | 10 of 10 |
| `src/jury_verdict.vy` | NoxJury | `test_jury.py`, `test_jury_calls.py`, `test_jury_epoch.py`, `test_jury_minimum.py`, `test_jury_step.py`, `test_jury_count_cycles.py`, `test_differential_jury.py`, `test_disputes.py`, `test_jury_panel_edges.py`, `test_jury_count.py` | 31 | 4 | 0 | 24 of 27 |
| `src/jury_draw.vy` | NoxJury | `test_jury.py`, `test_jury_calls.py`, `test_jury_epoch.py`, `test_jury_minimum.py`, `test_jury_step.py`, `test_jury_count_cycles.py`, `test_differential_jury.py`, `test_disputes.py`, `test_jury_panel_edges.py`, `test_jury_count.py` | 46 | 4 | 0 | 39 of 42 |
| `src/jury_state.vy` | NoxJury, jury count harness | `test_jury.py`, `test_jury_calls.py`, `test_jury_epoch.py`, `test_jury_minimum.py`, `test_jury_step.py`, `test_jury_count_cycles.py`, `test_differential_jury.py`, `test_disputes.py`, `test_jury_panel_edges.py`, `test_jury_count.py`, `test_jury_draw_tries.py` | 102 | 16 | 1 | 77 of 85 |
| `src/proof_claims.vy` | NoxProofBounty | `test_bounty.py`, `test_bounty_invariant.py`, `test_differential_bounty.py` | 35 | 2 | 0 | 30 of 33 |
| `src/proof_judging.vy` | NoxProofBounty | `test_bounty.py`, `test_bounty_invariant.py`, `test_differential_bounty.py`, `test_proof_edges.py` | 48 | 11 | 0 | 34 of 37 |
| `src/proof_seal.vy` | NoxProofBounty | `test_bounty.py`, `test_bounty_invariant.py`, `test_differential_bounty.py`, `test_proof_edges.py` | 47 | 16 | 6 | 25 of 25 |
| `src/proof_state.vy` | NoxProofBounty | `test_bounty.py`, `test_bounty_invariant.py`, `test_differential_bounty.py`, `test_proof_edges.py` | 32 | 0 | 0 | 26 of 32 |
| `src/tpm_challenges.vy` | NoxTpmChallenge | `test_tpm_challenge.py`, `test_tpm_audit.py`, `test_tpm_audit_world.py`, `test_tpm_key_moves.py`, `test_tpm_split_panel.py`, `test_tpm_edges.py` | 25 | 1 | 0 | 23 of 24 |
| `src/tpm_audit.vy` | NoxTpmChallenge | `test_tpm_challenge.py`, `test_tpm_audit.py`, `test_tpm_audit_world.py`, `test_tpm_key_moves.py`, `test_tpm_split_panel.py`, `test_tpm_edges.py` | 11 | 0 | 0 | 11 of 11 |
| `src/tpm_state.vy` | NoxTpmChallenge | `test_tpm_challenge.py`, `test_tpm_audit.py`, `test_tpm_audit_world.py`, `test_tpm_key_moves.py`, `test_tpm_split_panel.py`, `test_tpm_edges.py` | 17 | 0 | 0 | 13 of 17 |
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
| `settle_channels.vy:175`, `or` to `and` for an unknown or closed channel | an unknown channel has expiry 0 and a closed one is past expiry plus grace, so the check after it refuses both |
| `settle_orders.vy:146`, the state of a new order 0 to 1 | `buy` and `buyEscrowed` set the state before anything reads it |
| `settle_bounties.vy:144`, `i < n` to `<=` | the slot past the last claim is empty, and a statement for an empty machine fails the active check first |
| `settle_bounties.vy:184`, the deposit of a bounty dispute 0 to 1 | the bounty verdict clears the record without reading the deposit |
| `settle_disputes.vy:49` and `:117`, the bound of `2**32` score challenges | out of reach: each challenge on a listing waits for its jury before the next opens |
| `settle_disputes.vy:140`, `DynArray[address, 5]` to 6 in `_pay_jurors` | an internal bound every caller already meets |
| `jury_seats.vy:29`, `range(8)` to `range(9)` in `_popcount` | the count is over a `uint8`, which has no ninth bit |
| `jury_verdict.vy:81` and `:106`, the outcome of a panel or appeal that fails 0 to 1 | an undecided settle and a failed appeal never read the outcome |
| `jury_verdict.vy:90`, the losers `DynArray[bytes32, 5]` to 6 | it holds what `_split` returns, at most five |
| `jury_draw.vy:59` and `:61`, the values of `MOVED` and `SHORT` | the one caller compares the result with `SHORT` by name; neither value is stored or logged |
| `jury_draw.vy:75`, `queueHead < queueTail` to `<=` | an empty queue holds a zero id at its tail, never a panel id |
| `proof_claims.vy:135`, `:165`, `:166`; `proof_judging.vy:76`, `:91`, `:136`, a claim loop `range(8)` to `range(9)` or the claim index 8 to 9 | a bounty holds at most eight claims, so each loop breaks at the claim count first, and an index past the last claim fails `at < 8` either way |
| `proof_state.vy:57` to `:59`, the claimants, commits and proofs `bytes32[8]` to 9 | they change only the storage layout of a bounty, which no getter returns whole, and a claim index never passes 7 |
| `proof_state.vy:113`, the unlock loop `range(8)` to `range(9)` | it breaks at the claim count first |
| `proof_state.vy:121`, the payees `DynArray[address, 8]` to 9 in `_share` | an internal bound every caller already meets |
| `proof_state.vy:127`, the share of no payee 0 to 1 | with no payee the share is multiplied by 0 and credited to no one |
| `tpm_challenges.vy:66`, `n < MAX_CHALLENGES` to `<=`; `tpm_state.vy:26`, `2**32` to `2**33` or `3**32` | out of reach: each challenge of a machine waits for its jury before the next opens |
| `tpm_state.vy:67`, the payees `DynArray[address, 5]` to 6 in `_split` | an internal bound every caller already meets |
| `tpm_state.vy:72`, the share of no payee 0 to 1 | with no payee the share is multiplied by 0 and credited to no one |
| `bond_admit.vy:148`, the reward debt of a new machine 0 to 1 | `_rebase` sets it three lines later, before anything reads it |
| `block_mix.vy:41`, `b < 128` to `<=` or 128 to 129 | byte 128 read as itself or as an empty string moves the parse to the same next byte, and no field that must hold 128 or 160 is read through `_item` |
| `block_mix.vy:52`, the length loop `range(2)` to `range(3)` | the length has at most two bytes, so the loop breaks first |
| `block_mix.vy:64`, `:65`, `:70`, `:71`, a start and size 0 to 1 | each is assigned from `_item` before it is read |
| `bond_state.vy:119` and `:133`, `MAX_CLIENTS - 1` to `+ 1` | the clients argument holds at most three entries by its type, and the loop breaks at its length first |
| `bond_state.vy:308` and `:330`, `<=` to `<` and `and` to `or` against `AMOUNT_MAX` | out of reach: the token supply is under 2^61 times 10^9 base units (`docs/economics.md`), far below 2^96 |
| `bond_state.vy:318`, `held >= m.bond` to `>` | at equality both branches give 0 |
| `bond_draw.vy:143` and `:144`, the loss counts 0 to 1 | `_downs` assigns both before they are read |
| `bond_draw.vy:165`, `:178`, `:194`, a tree loop `DEPTH + 1` to `+ 2` | each loop leaves the tree, or runs out of step, by its last pass, and a pass with a step of 0 changes nothing returned |
| `bond_draw.vy:196`, `nxt <= CAPACITY` to `<` | the search reaches the root node only on its first step, where it holds the whole total, which a target is always below |
| `bond_draw.vy:209` to `:216`, the prefix sum | `_prefix` is read only by the test harness; the bond bytecode is unchanged |
| `bond_blake3.vy:22`, `PERM` | the permutation is written out in `_compress`; the constant is not read |
| `bond_blake3.vy:48`, `t` 0 to 1 | assigned before it is read |
| `bond_blake3.vy:147`, `r < 6` to `<=` or 7 | a permutation after the last round is never read |
| `bond_blake3.vy:157`, `Bytes[1088]` to 1089 in `_le32` | an internal bound every caller already meets |
| `bond_blake3.vy:171`, the block loop bound 16 to 17 | 1024 bytes are at most 16 blocks |
| `bond_blake3.vy:180`, `n > 64 * b` to `>=` | at equality both branches give a block length of 0 |
| `NoxWorkSettlement.vy:118`, `NoxChunkEscrow.vy:491`, `NoxListingRegistry.vy:169`, the extensions `DynArray[uint256, 1]` to 2 in `eip712Domain` | the array returned is always empty, which encodes the same under either bound |
| `v4_header.vy:16`, `:18`, `:42` `and` to `or`; `NoxV4Verifier.vy:54` | the verifier itself refuses a proof under 40 bytes, and its calldata types cap the proof, the words and the image |
| `v4_header.vy:30`, the shift of the high byte | the field reads as 7 or 1 only with its high byte 0, whatever the shift |
| `v4_transcript.vy:19`, `:72`, `:131`, `w < P` to `<=`, P to P + 1; `:68`, `:127`, the draw rounds | they differ only when a keccak lane equals p, or a round of draws falls short, chance below 2^-64 |
| `v4_transcript.vy:93`, `v4_program.vy:70`, a `DynArray` bound of 64 to 65 | an internal bound every caller already meets |
| `v4_program.vy:73`, `:80`, `:81`, `:110`, `:112`, a byte count 8 to 9 | `_be` reads 8 bytes for any count but 1 and 2 |
| `v4_compose.vy:46`, the batch inverse seed 1 to 2 | the seed multiplies every prefix and divides out of the one inverse |
| `v4_deep.vy:99`, the zero denominator check | a query point meets z or z g only for a challenge in the base field, chance below 2^-64 |
| `v4_decode.vy:24`, `:67`; `:80` to `:144`, 43 mutants in all | the byte swap differs only above 2^16, past every bound; each early bound either tightens past any proof v4 encodes or lets the call on to `_fields`, the final `i == end` or the width check of `v4_trees.vy`, which refuse it |
| `jury_state.vy:59`, the exclusions `DynArray[bytes32, 14]` to 15 | an appeal excludes at most nine machines and five jurors |
| `jury_state.vy:153` and `:164`, `i < seated` to `<=` | the slot past the seated jurors is empty, and a machine id never is |
| `jury_state.vy:210` to `:212`, the count words 0 to 1 | the `drawCounts` result overwrites all three before they are read |
| `jury_state.vy:234` and `:237`, `>` to `>=` | at equality both branches give 0 |

Every other mutant the first pass left alive now fails a test added for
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
| `nox_flow.vy:42`; `settle_pools.vy:55`, `:58`, `:113`, `:137`, a share or send of one wei, a claimed share, a pot with no weight, a second roll | `test_pool_edges.py`, one test each |
| `settle_channels.vy:23`, `:87`, `:93`, `:119`, `:144`, `:167`, `:179`, `:181`, `:184` | `test_channel_edges.py`: the batch of 65, each zero address, the open nonce, the top up log, the replay log, a rest of one wei, each voucher field alone, the listing unit |
| `settle_orders.vy:22`, `:23`, `:26`, `:27`, `:73`, `:145`, `:146`, `:147`, `:158`, `:169` | `test_order_edges.py`: orders of one wei paid, confirmed and refunded, each state and outcome, the next nonce |
| `settle_listings.vy:18`, `:85`, `:127`, `:178` | `test_listing_edges.py` and `test_channels.py`: kind and price model bounds, each statement field alone, a lost score challenge |
| `settle_bounties.vy:28` to `:180`; `settle_bounty_close.vy:39`, `:86`, `:89` | `test_settle_bounty_edges.py`: each window at its second, a reward of one wei, the next nonce, each state and outcome, nine claims, the panel exclusions, a lapse of none or one claim, a verdict bit past the claims |
| `settle_disputes.vy:57`, `:94`, `:114`, `:118`, `:133`, `:148`, `:153`, `:165`, `:182`, `:186`, `:197` | `test_dispute_edges.py`: a contest at its last second, a score challenge without a claim or listing, one winner and none, a failed score jury, a deposit and a bond of one wei, no fee |
| `jury_votes.vy:41`, `:64`; `jury_seats.vy:54`, `:81`; `jury_appeal.vy:44`, `:99` to `:103` | `test_jury_edges.py`: the commit, reveal and appeal windows at their last second, a vote with bits past the outcome, a panel with one loser, an appeal credit withdrawn once |
| `jury_verdict.vy:108`, `:134`, `:140`; `jury_draw.vy:29`, `:83`, `:91`; `jury_state.vy:21`, `:22`, `:31`, `:41`, `:118`, `:119`, `:198`, `:222`, `:223`, `:233`, `:235` to `:238` | `test_jury_panel_edges.py` and `test_jury_count.py`: a failed panel outcome, an upheld appeal with one winner, none or a remainder, ten exclusions and five clients, a draw at the last block its hash lasts, a short draw, vote bits past the eighth, the appeal round and state, a client the bond does not name, the draw block across an epoch, the draw count on chosen count words |
| `proof_judging.vy:103`, the winners `DynArray[address, 5]` to 6 in `onVerdict` | `test_a_verdict_of_five_winners_is_taken_and_of_six_refused`, a raw call from the jury address |
| `proof_seal.vy:83`, `:90`; `proof_state.vy:34` to `:36`, `:88`, `:99` | `test_proof_edges.py`: a wrap checked against the key of its own juror, each wrap in its own log field, each unmet reason by value, a credit of one wei, and a jury whose fifth client slot reverts as in `src/jury_state.vy` |
| `tpm_challenges.vy:52`, `:114`; `tpm_audit.vy:52`; `tpm_state.vy:19`, `:59` | `test_tpm_edges.py`: the subject kind of the jury, a fee and a share of one wei, a not-genuine verdict on a machine with no bond left, an audit at the first block of its epoch and at the 257th after |
| `bond_admit.vy:66`, `:134`, `:143`, `:147`, `:148`, `:158` | `test_bond_admit_edges.py`: a reference block exactly 256 back, a zero operator or owner alone, the slot of each machine, the exit time and lock of a new machine, the attestation number of its first posture |
| `block_mix.vy:19`, `:43` to `:50`, `:67`, `:76` | `test_block_mix_edges.py`: a string of 60 bytes, an empty, short and long list before the mix, a header under 256 bytes, the mix as the last field, a mix cut short, three length bytes, a header of 1024 and 1025 bytes |
| `bond_state.vy:44`, `:50`, `:53`, `:123`, `:124`, `:136`, `:137`, `:233`, `:235` | `test_bond_state_edges.py`: the exit status, the cap doubled at exactly one year and capped below its ceiling, no fifth genesis slot, each bad constructor argument alone, three clients recorded and a zero one refused |
| `bond_state.vy:244` to `:291` | `test_bond_state_edges.py`: solvency short by one wei of any owed part, the reward a top up pays, a top up at the second the warmup ends, the warming bond an exit clears |
| `bond_state.vy:317`, `:320`, `:328`, `:344` | `test_bond_seat_record.py`: no seat reserved in a new epoch, a second touch in an epoch, bond owed to a seat and seat debt counted as held |
| `bond_draw.vy:28`, `:141`, `:175`, `:198`, `:200` | `test_bond_draw_edges.py`: a write seen from the first block of the next epoch, every target over a tree with an empty slot and the last slot, a removal outside the tree, a genesis machine that exits |
| `NoxTpmChallenge.vy:78` to `:82` | `test_a_credit_is_withdrawn_whole_and_only_once` |
| `NoxChunkEscrow.vy:204`, `:345` | `test_escrow_edges.py`: an order of one wei, a release refused at the last second of the dispute window |
| `NoxProofBounty.vy:114`, `:119` | `test_proof_edges.py`: the OS seal call with five distinct wraps, calldata of 99 and 100 bytes |
| `v4_header.vy:42` | `test_the_header_takes_a_proof_of_40_bytes_and_of_131072` |
| `v4_transcript.vy:87` | `test_a_nonce_one_bit_short_of_the_last_grind_is_refused`, a nonce found by search |
| `v4_transcript.vy:111`, `:112` | `test_each_statement_count_alone_is_held_to_its_value`, through the transcript harness |
| `v4_decode.vy:82`, `:90` | `test_a_word_of_p_is_refused_at_any_place_in_a_field_array`, `test_a_proof_cut_inside_a_count_word_is_refused` |
| `v4_deep.vy:103` | `test_a_value_off_only_in_the_second_coordinate_is_refused` |
| `NoxV4Verifier.vy:70` | `test_the_length_check_holds_the_proof_and_the_image` |
| `jury_state.vy:19`, `MAX_TRIES` 64 to 65 | `test_jury_draw_tries.py`: a fifth seat on the last of 64 tries and one that needs a 65th, on subjects found by a mirror of the draw |

The tool itself is held by `tests/test_mutate.py`; 9 of 9 changes to the
tool by hand fail it.

The fuzzed accounting of `tests/test_bond_reward.py` missed the harvest
survivors: a harvest that never pays leaves its share set aside, and every
token still balances. The added tests check each share to the wei.

Most `bond_slash.vy` survivors sat on paths the tests reach only through
the jury: a top up between a seat and its forfeit, a wei owed or in debt,
and the log of each slash reason. Three more, at `bond_slash.vy:265` and
`:266`, fall to the jury files once they join the run.

The settlement bounty had no tests of its own: `tests/test_bounty.py`
covers `NoxProofBounty`, and only three cases in `tests/test_disputes.py`
reached `src/settle_bounties.vy`. Its first pass caught 19 of 38.

The release registry needed no new test: its tests caught every mutant
on the first pass.

The jury credit withdrawal had no test: an appeal credit was checked but
never withdrawn.

The jury draw count of review J2 was reached only with words of an old
tag, so its base, loss and genesis arithmetic ran in no test.
`tests/harness/jury_count_harness.vy` and a count stub now set each word.

The test jury of the proof bounty answered `clients(4)` with the zero
address, where `NoxJury` reverts; `tests/harness/proof_jury.vy` now
reverts there too, so a pairing loop past four clients fails as it would
on the real jury.

The class counts of `bond_draw.vy` and the draw weight of
`bond_state.vy` fall to the jury count and panel files once they join
the run. The fuzzed draw model picked random targets and so never one
on a slot boundary, where `:198` and `:200` differ.

The contract files themselves were run on 2026-12-16. No test
withdrew credit from the TPM challenge until then.

The STARK verifier was run on 2026-12-18: each module against its own
tests, then each survivor against the compose, DEEP and end to end
verifier tests, which reach the decoded layout and the replayed
transcript as a proof does.

Not run: the shielded pool (`NoxShieldPool.vy`, `shield_*.vy`).
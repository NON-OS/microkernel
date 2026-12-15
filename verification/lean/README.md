# NØNOS Lean specification proofs

Lean 4 proofs of NØNOS **abstract security theorems**. They are the top of a
refinement chain: Lean states and proves the property about a mathematical
model, and the code-level proofs elsewhere in this repository discharge that
same property on the implementation that actually runs.

```
Lean (this directory)      abstract security theorem        "the model is safe"
        │  refined onto
        ▼
Verus / Kani               the real Rust operations         "the code matches the model"
        │  rests on
        ▼
Runnable KATs / fuzz       the real primitives              "the primitives are correct"
```

This is the difference from a Lean-only kernel: a model proof on its own has a
model-implementation gap. Each theorem in the table below has a named
counterpart that checks the *code*. Many other modules have none: they are
models only, level 3 in `REFINEMENT.md`, which lists which is which.

| Lean theorem | Refined onto the code by |
|---|---|
| `AntiRollback.update_never_lowers_floor`, `no_rollback_after_boot` | `nonos-bootloader/boot_proofs`: the TPM floor of the loader read and raise against a TPM scripted to the specification (raise never lowers; an undefined counter reads above its old floor), `floor_rule` per profile; the same files on swtpm in `userland/tpm_enroll_proofs` |
| `Capability.grant_adds` / `revoke_drops` / `attenuate_confines` | `verification/verus/src/capabilities.rs` (Verus over the bit ops) |
| `Isolation.no_wx_page` | `userland/kernel_proofs` W^X (`to_pte_flags`, runnable + Kani) |
| `Isolation.accepted_stays_in_user_space` | `userland/kernel_proofs` user-copy (`check_range`, runnable + Kani) |
| `Authorization.empty_token_denied` / `allow_monotone` | `userland/kernel_proofs` cap-table (`is_allowed`, runnable) |
| `Ipc.zero_length_rejected` / `oversized_rejected` | Verus `ipc_lengths.rs` + `IpcMessage::new` |
| `Paging.subset_trans` / `confined_preserves_no_wx` | Verus `page_permissions.rs` (bit ops) |
| `Crypto.wrong_tag_rejected` / `acceptance_iff_equal` | `userland/crypto_proofs` `ct_eq` correctness + KATs (#265) |
| `Path.leading_dotdot_neutralized` / `up_moves_toward_root` | `userland/fs_proofs` path normalization (Kani + runnable) |
| `Capability.attenuate_is_glb` / `grant_is_lub` | Verus `capabilities.rs` confinement legs; the bound-optimality legs are model-side algebra |
| `Paging.meet_is_glb` / `subset_antisymm` | Verus `page_permissions.rs` (`permission_subset_is_monotonic`) |
| `PagingGlobal.user_never_global` / `user_entry_never_survives_switch` | Verus `page_global.rs` (bit ops); `userland/kernel_proofs` `user_not_global` over both encoders; extracted `PolicyRefinement.extracted_user_page_never_global` |
| `Authorization.denied_below` / `subsumes_trans` | `userland/kernel_proofs` cap-table (contrapositive of `allow_monotone`) |
| `Spawn.only_attested_capsules_run` | `src/security/capsule_attest` `#[must_use]` gate + `src/kernel_core/process_spawn/capsule_spawn/runner/attest_gate.rs` (admit only on Ok) |
| `BootImage.accepted_region_stays_in_bounds` / `an_escaping_region_is_rejected` | `nonos-bootloader/boot_proofs` footer parser (Kani total + ~125k crafted footers) |
| `Loader.accepted_table_inside_file` / `truncated_header_rejected` | `userland/kernel_proofs` `elf_tests.rs` (`program_header_table_never_overflows_or_escapes_the_file`) |
| `Syscall.decode_is_total` / `known_ids_round_trip` | `userland/kernel_proofs` (`syscall_decode_is_total`, `syscall_id_decode_and_registry_agree_for_all_ids`, Kani all u64) |
| `NetParse.accepted_payload_in_bounds` / `a_pointer_ends_the_walk` | `userland/net_proofs` (`compression_pointers_terminate_and_do_not_loop`) + `fs_proofs` parser Kani harnesses |
| `BlockIO.accepted_request_stays_on_disk` / `an_escaping_request_is_rejected` | `userland/driver_proofs` (`rw_parse_is_total_and_bounded`, runnable + Kani) |
| `UsbHid.a_zero_length_record_is_rejected` / `bindings_never_exceed_the_cap` | `userland/usb_proofs` (`descriptor_walk_terminates_and_binding_count_is_bounded`) |
| `Stark.Field` ring laws / `results_are_canonical` | `userland/stark_proofs` `field_tests.rs` on the real Goldilocks code; multiplicative inverses stay code-side (`every_nonzero_element_has_an_inverse`) |
| `Stark.Merkle.acceptance_iff_recomputation` / `distinct_leaves_give_distinct_roots` | `userland/stark_proofs` `merkle_tests.rs`; binding is conditional on compression injectivity (BLAKE3 collision resistance stays assumed) |
| `Stark.Attest.accepted_leaf_is_enrolled` / `a_proof_for_one_capsule_is_rejected_for_another` | `userland/stark_proofs` `air_tests.rs` (`an_enrolled_capsule_attestation_is_accepted`, `attestation_is_denied_for_a_different_capsule_or_root`); composes Merkle binding + Fiat-Shamir binding |
| `Stark.Fri.enough_folds_reach_a_constant` / `a_mismatched_final_layer_is_rejected` | `userland/stark_proofs` `fri_tests.rs` (honest low-degree verifies, high-degree rejected) + the `FinalLayerConstant` AIR in `recursive_verifier_tests.rs` |
| `Stark.Fold.eval_split` / `evens_length` / `odds_length` | the FRI split identity `f(x) = f_even(x^2) + x f_odd(x^2)` and the coefficient halving that makes folding shrink the degree; `userland/stark_proofs` `fri_tests.rs` |
| `Stark.Fold.the_honest_fold_reaches_a_constant` | the concrete form of the FRI conclusion on the real polynomial: a word of length at most `2^r` folded `r` times is a single coefficient, binding `Fri.enough_folds_reach_a_constant` abstract bound to the actual iterated fold |
| `Stark.Lookup.non_table_value_has_zero_multiplicity` / `present_value_has_positive_multiplicity` | `userland/stark_proofs` `air_tests.rs` (`an_out_of_table_value_is_rejected`, `the_lookup_is_sound_under_a_transcript_challenge`) |
| `Stark.Permutation.perm_preserves_count` / `a_missing_value_is_not_a_permutation` | `userland/stark_proofs` `air_tests.rs` (`a_permutation_argument_verifies`, `a_non_permutation_is_rejected`) |
| `Stark.RunningSum.final_is_total` / `conservation` / `follows_pins_the_trace` | the additive accumulator value conservation rests on: the column ends at its total (boundary check reads the sum), and the per-row transition constraints pin the trace given its start; gives `sum(inputs) = sum(outputs) + fee` with no inflation, the shielded-pool value gate |
| `Stark.NullifierSet.a_recorded_nullifier_cannot_be_respent` / `spend_only_grows` | double-spend soundness as a state machine over the spent set: a fresh nullifier is recorded, a spent one is rejected, the set only grows, and a recorded nullifier can never be spent again; no note is spent twice, the pool balance-safety guard |
| `Stark.Pool.every_reachable_pool_is_solvent` | the solvency capstone: the held balance exactly backs the shielded total after any sequence of deposits and withdrawals, with withdraw gated through the nullifier guard; the on-chain solvency invariant an auditor demands, proven over all traces |
| `Stark.AssociationSet.an_excluded_deposit_cannot_pass` / `the_registry_only_grows` | decentralized compliance without a gatekeeper: a withdrawal accepted against a set that excludes a commitment cannot be a spend of it (choosing a clean set proves clean funds without deanonymizing), and the registry of published sets is append-only and permissionless so no publisher can censor another or invalidate an old proof |
| `Stark.Commitment.commitment_binds_value` / `distinct_values_distinct_commitments` | the note commitment fixes the amount: under the injectivity of the hash (its collision resistance, a named hypothesis discharged by the Poseidon KATs) equal commitments force equal values, so a deposit cannot be reopened to a different amount |
| `Stark.FeeRouter.route_conserves` / `an_accepted_fee_is_within_cap` | revenue integrity: the three fee shares sum to exactly the fee (no mint, no leak), and any fee governance sets is at or below the hard cap, so it cannot rug users by raising the rate |
| `Stark.RootWindow.a_pushed_root_is_accepted` / `the_window_never_exceeds_the_cap` | the recent-roots window so proofs and deposits do not race: a freshly committed root is accepted, the buffer is bounded by its cap and ages deterministically, and only committed roots verify |
| `Stark.Staking.rewards_never_exceed_fees` | the no-inflation invariant of staking, over all traces: total rewards distributed never exceed total fees funded, so yield is a claim on real revenue and nothing is minted |
| `Stark.CopyConstraint.wiring_forces_equality` / `a_broken_wire_is_rejected` | `userland/stark_proofs` `air_tests.rs` (`a_value_is_bound_across_two_fused_regions`) |
| `Stark.Polynomial.eval_mul` / `zerofier_vanishes_at_a_point` / `zerofier_nonzero_off_the_points` | `userland/stark_proofs` `poly_tests.rs` (`evaluation_matches_the_defining_sum`, `the_low_degree_extension_recovers_the_polynomial`) |
| `Stark.Polynomial.factor` / `root_divides` / `roots_divide` | the factor theorem and root structure, proved from scratch with core tactics; the degree-free form of "no more roots than degree", underpinning the FRI and argument soundness |
| `Stark.Polynomial.agreement_divides_by_zerofier` | the Reed-Solomon agreement structure FRI proximity rests on: two polynomials agreeing on distinct points differ by a zerofier multiple |
| `Stark.Polynomial.root_bound` | the numeric Schwartz-Zippel core, proved outright: a polynomial vanishing at as many distinct points as its length is zero, so a nonzero polynomial has fewer roots than its degree |
| `Stark.Extension.low_degree_extension_is_unique` / `distinct_low_degree_polys_disagree` | the Reed-Solomon uniqueness the proximity test rests on: two polynomials of degree below n agreeing on n distinct points are equal, so a codeword is pinned to one low-degree polynomial once it agrees past the degree; follows from `root_bound` on the difference |
| `Stark.Constraint.constraint_holds_iff_quotient_exists` / `a_broken_constraint_has_no_quotient` | the AIR soundness grounded in the polynomial facts: the low-degree quotient exists iff the constraints hold on the trace domain; discharges the argument via `roots_divide` rather than assuming it |
| `Stark.Constraint.the_quotient_is_pinned` | the prover cannot wiggle the witness: any two low-degree quotients for the same constraint agree everywhere off the domain, since the zerofier is nonzero there and cancels, so the object the FRI test checks is determined |
| `Stark.Instance.honest_run_has_a_quotient` / `tampered_run_has_no_quotient` | a worked bit-gate AIR (`C = W(W-1)`) with concrete traces, so soundness is not vacuous: an honest bit column is accepted and a column with a non-bit row is rejected, both through the abstract soundness; matches the bit-decomposition gate in `userland/stark_proofs` `air_tests.rs` |
| `Stark.Transcript.challenge_is_determined` / `order_changes_the_state` | `userland/stark_proofs` `transcript_tests.rs` (determinism, one-bit change re-randomizes, `absorb_order_matters`) |
| `Attestation.no_impersonation` / `sender_independent_of_claim` | `userland/fs_proofs` caller attestation (kernel mirror path, impersonation rejection, `proof_split_caller_no_impersonation` Kani) |
| `Zeroization.no_secret_survives` / `reused_region_leaks_nothing` | kernel zeroization on capsule teardown and page reclaim |

The proofs use only core Lean (no mathlib), so any recent `leanprover/lean4`
toolchain checks them.

## Reproduce

```sh
cd verification/lean
lake build          # 0 errors == all theorems verified
```

The `lean` jobs in `.github/workflows/verify.yml` and `.github/workflows/lean.yml` run this on pull requests and on pushes to `main` and `develop`.

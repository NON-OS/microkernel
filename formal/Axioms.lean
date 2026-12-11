/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The axiom closure of every headline theorem, printed by Lean. CI runs this
file through formal/scripts/check_axioms.sh, which fails on `sorryAx` or on
any axiom outside Lean standard three (propext, Classical.choice,
Quot.sound). The model adds no axiom of its own: the cryptographic primitives
are parameters of `Formal.Platform`.
-/

import Formal

#print axioms Formal.capability_monotonicity
#print axioms Formal.capability_bound_any_rule
#print axioms Formal.capability_monotonicity_without_admin
#print axioms Formal.AdminGrant.old_rule_grant_exceeds_admitted
#print axioms Formal.AdminGrant.fixed_rule_refuses_the_old_witness
#print axioms Formal.admission_soundness
#print axioms Formal.syscall_gate_completeness
#print axioms Formal.syscall_outside_allowlist_denied
#print axioms Formal.syscall_within_manifest
#print axioms Formal.only_attest_doc_negates
#print axioms Formal.wx_preservation
#print axioms Formal.isolation_preservation
#print axioms Formal.caps_change_only_by_target
#print axioms Formal.empty_word_reaches_only_tty_query_or_random
#print axioms Formal.launcher_matters_only_for_app_launch
#print axioms Formal.every_abi_number_is_claimed
#print axioms Formal.handler_requires_capability
#print axioms Formal.revoke_takes_effect
#print axioms Formal.quarantine_takes_effect
#print axioms Formal.dead_holds_nothing
#print axioms Formal.spawn_starts_empty
#print axioms Formal.ipc_touches_only_receiver
#print axioms Formal.revoke_bound
#print axioms Formal.protected_service_answers_to_init

-- The target capability core (Formal/Cap): a specification, not yet bound to code.
#print axioms Formal.Cap.inv_reachable
#print axioms Formal.Cap.capability_integrity
#print axioms Formal.Cap.derived_within_ancestor
#print axioms Formal.Cap.derivation_acyclic
#print axioms Formal.Cap.ceiling_respected
#print axioms Formal.Cap.class_mask_fixed
#print axioms Formal.Cap.new_mask_bounded
#print axioms Formal.Cap.revocation_complete
#print axioms Formal.Cap.revoke_keeps_source
#print axioms Formal.Cap.delete_keeps_derivation
#print axioms Formal.Cap.authority_from_authority
#print axioms Formal.Cap.fresh_process_named_once
#print axioms Formal.Cap.exit_unnames
#print axioms Formal.Cap.revokeExec_spec
#print axioms Formal.Cap.inv_maskSet
#print axioms Formal.Cap.desc_clear1_iff
#print axioms Formal.Cap.leafWalk_revokeExec
#print axioms Formal.Cap.exists_leaf
#print axioms Formal.Cap.revokeExec_partial
#print axioms Formal.Cap.revokePartial_lookup
#print axioms Formal.Cap.revoke_enabled
#print axioms Formal.Cap.ipcinv_reachable
#print axioms Formal.Cap.blocked_sender_holds_send
#print axioms Formal.Cap.reply_only_to_caller
#print axioms Formal.Cap.reply_once
#print axioms Formal.Cap.delivery_authorized
#print axioms Formal.Cap.notification_authorized
#print axioms Formal.Cap.badge_origin
#print axioms Formal.Cap.meminv_reachable
#print axioms Formal.Cap.no_frame_aliasing
#print axioms Formal.Cap.sealed_not_writable
#print axioms Formal.Cap.sealed_stays
#print axioms Formal.Cap.map_authorized
#print axioms Formal.Cap.sched_priority_bound
#print axioms Formal.Cap.max_inherited
#print axioms Formal.Cap.level_bounded
#print axioms Formal.Cap.pick_highest
#print axioms Formal.Cap.holds_origin
#print axioms Formal.Cap.authority_confinement
#print axioms Formal.Cap.authority_confinement_reachable
#print axioms Formal.Cap.badge_reachable
#print axioms Formal.Cap.badge_root
#print axioms Formal.Cap.ipc_badge_auth
#print axioms Formal.Cap.desc_obj
#print axioms Formal.Cap.slot_integrity
#print axioms Formal.Cap.slot_integrity_policy
#print axioms Formal.Cap.obj_integrity
#print axioms Formal.Cap.maps_integrity
#print axioms Formal.Cap.fresh_unique
#print axioms Formal.Cap.fresh_one_holder
#print axioms Formal.Cap.label_confinement
#print axioms Formal.Cap.label_confinement_reachable
#print axioms Formal.Cap.Job.qinv_reachable
#print axioms Formal.Cap.Job.base_reachable
#print axioms Formal.Cap.Job.never_starts_stopped
#print axioms Formal.Cap.Job.queued_at_most_once
#print axioms Formal.Cap.Job.ready_queued
#print axioms Formal.Cap.Job.flag_change_keeps_state
#print axioms Formal.Cap.Job.job_authorized
#print axioms Formal.Cap.FaultGroup.pass_frame
#print axioms Formal.Cap.FaultGroup.pass_ends
#print axioms Formal.Cap.FaultGroup.pass_status
#print axioms Formal.Cap.FaultGroup.no_join_after_pass
#print axioms Formal.Cap.FaultGroup.second_pass_noop
#print axioms Formal.Cap.FaultGroup.fault_frame
#print axioms Formal.Cap.FaultGroup.fault_ends_group
#print axioms Formal.Cap.FaultGroup.fault_leaves_none_live
-- The developer workbench (Formal/Workbench.lean). localSign_origin_assumed
-- is an assumption about the install path, not a headline, and is listed
-- with I-K3 as assumed rather than here.
#print axioms Formal.Workbench.member_within_ceiling
#print axioms Formal.Workbench.workbench_bit_only_in_role
#print axioms Formal.Workbench.workbench_admit_only_in_guest
#print axioms Formal.Workbench.revoked_holds_nothing
#print axioms Formal.Workbench.revoked_receives_nothing
#print axioms Formal.Workbench.label_never_shed
#print axioms Formal.Workbench.spawn_label
#print axioms Formal.Workbench.launch_needs_shell
#print axioms Formal.Workbench.member_send_confined
#print axioms Formal.Workbench.grants_change_only_by_shell
#print axioms Formal.Workbench.revoked_changes_only_by_shell
#print axioms Formal.Workbench.allow_change_only_by_shell
#print axioms Formal.Workbench.grant_restores
#print axioms Formal.Workbench.revoke_kills_tags
#print axioms Formal.Workbench.revoke_strikes_allow
#print axioms Formal.Workbench.pause_keeps_epoch
#print axioms Formal.Workbench.resume_keeps_epoch
#print axioms Formal.Workbench.pause_resume_keeps_tags
#print axioms Formal.Workbench.exec_keeps_label
#print axioms Formal.Workbench.boot_unlabelled
#print axioms Formal.Workbench.trace_nonvacuous
#print axioms Formal.Cap.SendToPid.reach_only
#print axioms Formal.Cap.SendToPid.stranger_refused
#print axioms Formal.Cap.SendToPid.step_parent
#print axioms Formal.Cap.SendToPid.replies_le_requests
#print axioms Formal.Cap.SendToPid.stranger_sends_le_asked
#print axioms Formal.Cap.InboxShare.take_bounded
#print axioms Formal.Cap.InboxShare.lowers_bounded
#print axioms Formal.Cap.InboxShare.one_flooder_leaves_room
#print axioms Formal.Cap.InboxShare.two_flooders_fill
#print axioms Formal.Cap.InboxTotal.totalCap_le
#print axioms Formal.Cap.InboxTotal.take_total_le
#print axioms Formal.Cap.InboxTotal.release_total_le
#print axioms Formal.Cap.InboxTotal.take_own_le
#print axioms Formal.Cap.InboxTotal.release_own_le
#print axioms Formal.Cap.InboxTotal.other_inbox_not_own
#print axioms Formal.Cap.DemandGroup.charge_by_group
#print axioms Formal.Cap.DemandGroup.run_fills_le
#print axioms Formal.Cap.DemandGroup.group_fills_bounded
#print axioms Formal.Cap.DemandGroup.spent_stays_spent
#print axioms Formal.admission_no_raw_net
#print axioms Formal.raw_net_bits
#print axioms Formal.Cap.DmaConsent.enters_needs_consent
#print axioms Formal.Cap.DmaConsent.refusing_never_enters
#print axioms Formal.Cap.DmaConsent.hardened_never_enters
#print axioms Formal.Cap.DmaConsent.air_gapped_never_enters
#print axioms Formal.Cap.DmaConsent.unit_never_enters
#print axioms Formal.Cap.DmaConsent.unbuilt_never_enters
#print axioms Formal.Cap.DmaConsent.enters_xor_wants
#print axioms Formal.Cap.DmaConsent.wants_only_when_applies
#print axioms Formal.Cap.DmaConsent.never_both
#print axioms Formal.Cap.DmaConsent.kernel_enters_only_with_flag
#print axioms Formal.Cap.DmaConsent.kernel_fails_closed
#print axioms Formal.Cap.FileRoot.taken_within
#print axioms Formal.Cap.FileRoot.not_local_refused
#print axioms Formal.Cap.FileRoot.ceiling_excludes
#print axioms Formal.Cap.FileRoot.narrow_inside
#print axioms Formal.Cap.FileRoot.never_widens
#print axioms Formal.Cap.FileRoot.rooted_no_whole_store
#print axioms Formal.Cap.FileRoot.read_root_only
#print axioms Formal.Cap.RelocPlace.aligned_word_one_page
#print axioms Formal.Cap.RelocPlace.old_rule_took_a_crossing_place
#print axioms Formal.Cap.RelocPlace.fixed_rule_refuses_every_crossing_place
#print axioms Formal.Cap.RelocPlace.piece_in_page
#print axioms Formal.Cap.RelocPlace.word_is_one_piece
#print axioms Formal.Nox.split_sum
#print axioms Formal.Nox.fee_bounds
#print axioms Formal.Nox.payee_plus_fee
#print axioms Formal.Nox.team_bounds
#print axioms Formal.Nox.creators_bounds
#print axioms Formal.Nox.work_bounds
#print axioms Formal.Nox.split_exact
#print axioms Formal.Nox.no_overflow
#print axioms Formal.Nox.step_solvent
#print axioms Formal.Nox.reachable_solvent
#print axioms Formal.Nox.reachable_held_le_cap
#print axioms Formal.Nox.capAt_mono
#print axioms Formal.Nox.capAt_eq
#print axioms Formal.Nox.caller_irrelevant
#print axioms Formal.Nox.team_no_power
#print axioms Formal.Nox.withdraw_own
#print axioms Formal.Nox.team_only_receives
#print axioms Formal.Nox.settle_pays
#print axioms Formal.Nox.shr_eq_div
#print axioms Formal.Nox.shl_fits
#print axioms Formal.Nox.capAt_le_ceiling
#print axioms Formal.Nox.capAt_saturates
#print axioms Formal.Nox.capAt_saturates_by_256
#print axioms Formal.Nox.lock_only_lockers
#print axioms Formal.Nox.lockers_fixed
#print axioms Formal.Nox.locked_le_bond
#print axioms Formal.Nox.paired_unique
#print axioms Formal.Nox.unpaired_cannot_lock
#print axioms Formal.Nox.Jury.majority_decides_bit
#print axioms Formal.Nox.Jury.bits_sum
#print axioms Formal.Nox.Jury.majority_decides
#print axioms Formal.Nox.Jury.no_quorum_no_verdict
#print axioms Formal.Nox.Jury.jury_fee_conserved
#print axioms Formal.Nox.Anon.accept_records
#print axioms Formal.Nox.Anon.no_second_accept
#print axioms Formal.Nox.Anon.one_claim_per_context
#print axioms Formal.Nox.Anon.distinct_machines_distinct_tags
#print axioms Formal.Nox.Anon.contexts_independent
#print axioms Formal.Nox.Anon.tag_not_leaf
#print axioms Formal.Nox.Anon.statement_release_live
#print axioms Formal.Nox.V4.kind_restricted
#print axioms Formal.Nox.V4.leaf_binds
#print axioms Formal.Nox.V4.weeks_independent
#print axioms Formal.Nox.V4.keys_independent
#print axioms Formal.Nox.V4.tag_not_key

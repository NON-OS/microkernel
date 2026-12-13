/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Every capability check the syscall table calls returns, on every token.

A check is `grants` (membership in the list of the token) and then `is_valid`,
which reads the kernel clock when the token has an expiry. The clock,
`time::timestamp_millis`, is opaque in the extraction: it is hardware. So the
checks are proved under the one hypothesis `clock`, that reading the clock
returns; a token with no expiry never reads it, and `is_valid_no_expiry`
below needs no hypothesis at all.
-/

import NonosExtraction.CapTableRefinementLemmas
open Aeneas Aeneas.Std Result
set_option linter.unnecessarySeqFocus false
set_option linter.unusedSimpArgs false
set_option linter.unusedTactic false
set_option linter.unreachableTactic false

namespace NonosExtraction.CapTableNeverFailsRefinement
open nonos_x_cap_table NonosExtraction.CapTable

/-- Reading the kernel clock returns. -/
def Clock : Prop := ∃ v, time.timestamp_millis = ok v

@[step]
theorem eq_never_fails (a b : Cap) :
    capabilities.types.defs.Capability.Insts.CoreCmpPartialEqCapability.eq a b ⦃ _ => True ⦄ := by
  simp [eq_spec]

@[step]
theorem grants_never_fails (t : Token) (c : Cap) :
    capabilities.token.types.query.CapabilityToken.grants t c ⦃ _ => True ⦄ := by
  simp [grants_spec]

@[step]
theorem grants_all_never_fails (t : Token) (s : Slice Cap) :
    capabilities.token.types.query.CapabilityToken.grants_all t s ⦃ _ => True ⦄ := by
  simp [grants_all_spec]

@[step]
theorem has_any_permission_never_fails (t : Token) :
    capabilities.token.types.query.CapabilityToken.has_any_permission t ⦃ _ => True ⦄ := by
  simp [capabilities.token.types.query.CapabilityToken.has_any_permission, alloc.vec.Vec.is_empty]

theorem not_expired_ok (t : Token) (clock : Clock) :
    ∃ b, capabilities.token.types.query.CapabilityToken.not_expired t = ok b := by
  obtain ⟨v, hv⟩ := clock
  unfold capabilities.token.types.query.CapabilityToken.not_expired core.option.Option.is_none_or
  cases t.expires_at_ms <;> simp [capabilities.token.types.query.CapabilityToken.not_expired.closure.Insts.CoreOpsFunctionFnOnceTupleU64Bool.call_once, hv]

@[step]
theorem not_expired_never_fails (t : Token) (clock : Clock) :
    capabilities.token.types.query.CapabilityToken.not_expired t ⦃ _ => True ⦄ := by
  obtain ⟨b, hb⟩ := not_expired_ok t clock; simp [hb]

theorem is_valid_ok (t : Token) (clock : Clock) :
    ∃ b, capabilities.token.types.query.CapabilityToken.is_valid t = ok b := by
  obtain ⟨b, hb⟩ := not_expired_ok t clock
  unfold capabilities.token.types.query.CapabilityToken.is_valid
  cases b <;> simp [hb, capabilities.token.types.query.CapabilityToken.has_any_permission, alloc.vec.Vec.is_empty]
  exact Classical.em _

@[step]
theorem is_valid_never_fails (t : Token) (clock : Clock) :
    capabilities.token.types.query.CapabilityToken.is_valid t ⦃ _ => True ⦄ := by
  obtain ⟨b, hb⟩ := is_valid_ok t clock; simp [hb]

/-- A token with no expiry is checked without the clock. -/
theorem is_valid_no_expiry_never_fails (t : Token) (h : t.expires_at_ms = none) :
    capabilities.token.types.query.CapabilityToken.is_valid t ⦃ _ => True ⦄ := by
  simp [is_valid_spec t h]

@[step]
theorem syscall_caps_checks_system_CapabilityToken_reaches_network_never_fails (t : Token) (clock : Clock) :
    syscall.caps.checks.system.CapabilityToken.reaches_network t ⦃ _ => True ⦄ := by
  obtain ⟨b, hb⟩ := is_valid_ok t clock
  unfold syscall.caps.checks.system.CapabilityToken.reaches_network
  simp only [grants_spec, bind_tc_ok]
  repeat' split
  all_goals first | (simp [hb]; done) | (step*; done) | (simp [hb]; cases b <;> simp <;> step*)

@[step]
theorem capabilities_token_types_authority_admin_CapabilityToken_can_device_enum_never_fails (t : Token) (clock : Clock) :
    capabilities.token.types.authority_admin.CapabilityToken.can_device_enum t ⦃ _ => True ⦄ := by
  obtain ⟨b, hb⟩ := is_valid_ok t clock
  unfold capabilities.token.types.authority_admin.CapabilityToken.can_device_enum
  simp only [grants_spec, bind_tc_ok]
  repeat' split
  all_goals first | (simp [hb]; done) | (step*; done) | (simp [hb]; cases b <;> simp <;> step*)

@[step]
theorem capabilities_token_types_authority_admin_CapabilityToken_can_set_time_never_fails (t : Token) (clock : Clock) :
    capabilities.token.types.authority_admin.CapabilityToken.can_set_time t ⦃ _ => True ⦄ := by
  obtain ⟨b, hb⟩ := is_valid_ok t clock
  unfold capabilities.token.types.authority_admin.CapabilityToken.can_set_time
  simp only [grants_spec, bind_tc_ok]
  repeat' split
  all_goals first | (simp [hb]; done) | (step*; done) | (simp [hb]; cases b <;> simp <;> step*)

@[step]
theorem capabilities_token_types_authority_admin_CapabilityToken_can_spawn_window_never_fails (t : Token) (clock : Clock) :
    capabilities.token.types.authority_admin.CapabilityToken.can_spawn_window t ⦃ _ => True ⦄ := by
  obtain ⟨b, hb⟩ := is_valid_ok t clock
  unfold capabilities.token.types.authority_admin.CapabilityToken.can_spawn_window
  simp only [grants_spec, bind_tc_ok]
  repeat' split
  all_goals first | (simp [hb]; done) | (step*; done) | (simp [hb]; cases b <;> simp <;> step*)

@[step]
theorem capabilities_token_types_authority_admin_CapabilityToken_can_enrol_dev_root_never_fails (t : Token) (clock : Clock) :
    capabilities.token.types.authority_admin.CapabilityToken.can_enrol_dev_root t ⦃ _ => True ⦄ := by
  obtain ⟨b, hb⟩ := is_valid_ok t clock
  unfold capabilities.token.types.authority_admin.CapabilityToken.can_enrol_dev_root
  simp only [grants_spec, bind_tc_ok]
  repeat' split
  all_goals first | (simp [hb]; done) | (step*; done) | (simp [hb]; cases b <;> simp <;> step*)

@[step]
theorem capabilities_token_types_authority_broker_CapabilityToken_can_driver_never_fails (t : Token) (clock : Clock) :
    capabilities.token.types.authority_broker.CapabilityToken.can_driver t ⦃ _ => True ⦄ := by
  obtain ⟨b, hb⟩ := is_valid_ok t clock
  unfold capabilities.token.types.authority_broker.CapabilityToken.can_driver
  simp only [grants_spec, bind_tc_ok]
  repeat' split
  all_goals first | (simp [hb]; done) | (step*; done) | (simp [hb]; cases b <;> simp <;> step*)

@[step]
theorem capabilities_token_types_authority_broker_CapabilityToken_can_mmio_never_fails (t : Token) (clock : Clock) :
    capabilities.token.types.authority_broker.CapabilityToken.can_mmio t ⦃ _ => True ⦄ := by
  obtain ⟨b, hb⟩ := is_valid_ok t clock
  unfold capabilities.token.types.authority_broker.CapabilityToken.can_mmio
  simp only [grants_spec, bind_tc_ok]
  repeat' split
  all_goals first | (simp [hb]; done) | (step*; done) | (simp [hb]; cases b <;> simp <;> step*)

@[step]
theorem capabilities_token_types_authority_broker_CapabilityToken_can_irq_never_fails (t : Token) (clock : Clock) :
    capabilities.token.types.authority_broker.CapabilityToken.can_irq t ⦃ _ => True ⦄ := by
  obtain ⟨b, hb⟩ := is_valid_ok t clock
  unfold capabilities.token.types.authority_broker.CapabilityToken.can_irq
  simp only [grants_spec, bind_tc_ok]
  repeat' split
  all_goals first | (simp [hb]; done) | (step*; done) | (simp [hb]; cases b <;> simp <;> step*)

@[step]
theorem capabilities_token_types_authority_broker_CapabilityToken_can_dma_never_fails (t : Token) (clock : Clock) :
    capabilities.token.types.authority_broker.CapabilityToken.can_dma t ⦃ _ => True ⦄ := by
  obtain ⟨b, hb⟩ := is_valid_ok t clock
  unfold capabilities.token.types.authority_broker.CapabilityToken.can_dma
  simp only [grants_spec, bind_tc_ok]
  repeat' split
  all_goals first | (simp [hb]; done) | (step*; done) | (simp [hb]; cases b <;> simp <;> step*)

@[step]
theorem capabilities_token_types_authority_broker_CapabilityToken_can_pio_never_fails (t : Token) (clock : Clock) :
    capabilities.token.types.authority_broker.CapabilityToken.can_pio t ⦃ _ => True ⦄ := by
  obtain ⟨b, hb⟩ := is_valid_ok t clock
  unfold capabilities.token.types.authority_broker.CapabilityToken.can_pio
  simp only [grants_spec, bind_tc_ok]
  repeat' split
  all_goals first | (simp [hb]; done) | (step*; done) | (simp [hb]; cases b <;> simp <;> step*)

@[step]
theorem capabilities_token_types_authority_broker_CapabilityToken_can_input_source_never_fails (t : Token) (clock : Clock) :
    capabilities.token.types.authority_broker.CapabilityToken.can_input_source t ⦃ _ => True ⦄ := by
  obtain ⟨b, hb⟩ := is_valid_ok t clock
  unfold capabilities.token.types.authority_broker.CapabilityToken.can_input_source
  simp only [grants_spec, bind_tc_ok]
  repeat' split
  all_goals first | (simp [hb]; done) | (step*; done) | (simp [hb]; cases b <;> simp <;> step*)

@[step]
theorem syscall_caps_checks_drive_CapabilityToken_can_drive_read_never_fails (t : Token) (clock : Clock) :
    syscall.caps.checks.drive.CapabilityToken.can_drive_read t ⦃ _ => True ⦄ := by
  obtain ⟨b, hb⟩ := is_valid_ok t clock
  unfold syscall.caps.checks.drive.CapabilityToken.can_drive_read
  simp only [grants_spec, bind_tc_ok]
  repeat' split
  all_goals first | (simp [hb]; done) | (step*; done) | (simp [hb]; cases b <;> simp <;> step*)

@[step]
theorem syscall_caps_checks_drive_CapabilityToken_can_drive_proof_never_fails (t : Token) (clock : Clock) :
    syscall.caps.checks.drive.CapabilityToken.can_drive_proof t ⦃ _ => True ⦄ := by
  obtain ⟨b, hb⟩ := is_valid_ok t clock
  unfold syscall.caps.checks.drive.CapabilityToken.can_drive_proof
  simp only [grants_spec, bind_tc_ok]
  repeat' split
  all_goals first | (simp [hb]; done) | (step*; done) | (simp [hb]; cases b <;> simp <;> step*)

@[step]
theorem syscall_caps_checks_fs_CapabilityToken_can_open_files_never_fails (t : Token) (clock : Clock) :
    syscall.caps.checks.fs.CapabilityToken.can_open_files t ⦃ _ => True ⦄ := by
  obtain ⟨b, hb⟩ := is_valid_ok t clock
  unfold syscall.caps.checks.fs.CapabilityToken.can_open_files
  simp only [grants_spec, bind_tc_ok]
  repeat' split
  all_goals first | (simp [hb]; done) | (step*; done) | (simp [hb]; cases b <;> simp <;> step*)

@[step]
theorem syscall_caps_checks_graphics_CapabilityToken_can_display_query_never_fails (t : Token) (clock : Clock) :
    syscall.caps.checks.graphics.CapabilityToken.can_display_query t ⦃ _ => True ⦄ := by
  obtain ⟨b, hb⟩ := is_valid_ok t clock
  unfold syscall.caps.checks.graphics.CapabilityToken.can_display_query
  simp only [grants_spec, bind_tc_ok]
  repeat' split
  all_goals first | (simp [hb]; done) | (step*; done) | (simp [hb]; cases b <;> simp <;> step*)

@[step]
theorem syscall_caps_checks_graphics_CapabilityToken_can_surface_create_never_fails (t : Token) (clock : Clock) :
    syscall.caps.checks.graphics.CapabilityToken.can_surface_create t ⦃ _ => True ⦄ := by
  obtain ⟨b, hb⟩ := is_valid_ok t clock
  unfold syscall.caps.checks.graphics.CapabilityToken.can_surface_create
  simp only [grants_spec, bind_tc_ok]
  repeat' split
  all_goals first | (simp [hb]; done) | (step*; done) | (simp [hb]; cases b <;> simp <;> step*)

@[step]
theorem syscall_caps_checks_graphics_CapabilityToken_can_surface_map_never_fails (t : Token) (clock : Clock) :
    syscall.caps.checks.graphics.CapabilityToken.can_surface_map t ⦃ _ => True ⦄ := by
  obtain ⟨b, hb⟩ := is_valid_ok t clock
  unfold syscall.caps.checks.graphics.CapabilityToken.can_surface_map
  simp only [grants_spec, bind_tc_ok]
  repeat' split
  all_goals first | (simp [hb]; done) | (step*; done) | (simp [hb]; cases b <;> simp <;> step*)

@[step]
theorem syscall_caps_checks_graphics_CapabilityToken_can_present_never_fails (t : Token) (clock : Clock) :
    syscall.caps.checks.graphics.CapabilityToken.can_present t ⦃ _ => True ⦄ := by
  obtain ⟨b, hb⟩ := is_valid_ok t clock
  unfold syscall.caps.checks.graphics.CapabilityToken.can_present
  simp only [grants_spec, bind_tc_ok]
  repeat' split
  all_goals first | (simp [hb]; done) | (step*; done) | (simp [hb]; cases b <;> simp <;> step*)

@[step]
theorem syscall_caps_checks_hardware_CapabilityToken_can_crypto_never_fails (t : Token) (clock : Clock) :
    syscall.caps.checks.hardware.CapabilityToken.can_crypto t ⦃ _ => True ⦄ := by
  obtain ⟨b, hb⟩ := is_valid_ok t clock
  unfold syscall.caps.checks.hardware.CapabilityToken.can_crypto
  simp only [grants_spec, bind_tc_ok]
  repeat' split
  all_goals first | (simp [hb]; done) | (step*; done) | (simp [hb]; cases b <;> simp <;> step*)

@[step]
theorem syscall_caps_checks_hardware_CapabilityToken_can_install_source_never_fails (t : Token) (clock : Clock) :
    syscall.caps.checks.hardware.CapabilityToken.can_install_source t ⦃ _ => True ⦄ := by
  obtain ⟨b, hb⟩ := is_valid_ok t clock
  unfold syscall.caps.checks.hardware.CapabilityToken.can_install_source
  simp only [grants_spec, bind_tc_ok]
  repeat' split
  all_goals first | (simp [hb]; done) | (step*; done) | (simp [hb]; cases b <;> simp <;> step*)

@[step]
theorem syscall_caps_checks_install_status_CapabilityToken_can_app_install_status_never_fails (t : Token) (clock : Clock) :
    syscall.caps.checks.install_status.CapabilityToken.can_app_install_status t ⦃ _ => True ⦄ := by
  obtain ⟨b, hb⟩ := is_valid_ok t clock
  unfold syscall.caps.checks.install_status.CapabilityToken.can_app_install_status
  simp only [grants_spec, bind_tc_ok]
  repeat' split
  all_goals first | (simp [hb]; done) | (step*; done) | (simp [hb]; cases b <;> simp <;> step*)

@[step]
theorem syscall_caps_checks_ipc_CapabilityToken_can_ipc_never_fails (t : Token) (clock : Clock) :
    syscall.caps.checks.ipc.CapabilityToken.can_ipc t ⦃ _ => True ⦄ := by
  obtain ⟨b, hb⟩ := is_valid_ok t clock
  unfold syscall.caps.checks.ipc.CapabilityToken.can_ipc
  simp only [grants_spec, bind_tc_ok]
  repeat' split
  all_goals first | (simp [hb]; done) | (step*; done) | (simp [hb]; cases b <;> simp <;> step*)

@[step]
theorem syscall_caps_checks_memory_CapabilityToken_can_allocate_memory_never_fails (t : Token) (clock : Clock) :
    syscall.caps.checks.memory.CapabilityToken.can_allocate_memory t ⦃ _ => True ⦄ := by
  obtain ⟨b, hb⟩ := is_valid_ok t clock
  unfold syscall.caps.checks.memory.CapabilityToken.can_allocate_memory
  simp only [grants_spec, bind_tc_ok]
  repeat' split
  all_goals first | (simp [hb]; done) | (step*; done) | (simp [hb]; cases b <;> simp <;> step*)

@[step]
theorem syscall_caps_checks_memory_CapabilityToken_can_deallocate_memory_never_fails (t : Token) (clock : Clock) :
    syscall.caps.checks.memory.CapabilityToken.can_deallocate_memory t ⦃ _ => True ⦄ := by
  obtain ⟨b, hb⟩ := is_valid_ok t clock
  unfold syscall.caps.checks.memory.CapabilityToken.can_deallocate_memory
  simp only [grants_spec, bind_tc_ok]
  repeat' split
  all_goals first | (simp [hb]; done) | (step*; done) | (simp [hb]; cases b <;> simp <;> step*)

@[step]
theorem syscall_caps_checks_memory_CapabilityToken_can_protect_memory_never_fails (t : Token) (clock : Clock) :
    syscall.caps.checks.memory.CapabilityToken.can_protect_memory t ⦃ _ => True ⦄ := by
  obtain ⟨b, hb⟩ := is_valid_ok t clock
  unfold syscall.caps.checks.memory.CapabilityToken.can_protect_memory
  simp only [grants_spec, bind_tc_ok]
  repeat' split
  all_goals first | (simp [hb]; done) | (step*; done) | (simp [hb]; cases b <;> simp <;> step*)

@[step]
theorem syscall_caps_checks_system_CapabilityToken_can_debug_never_fails (t : Token) (clock : Clock) :
    syscall.caps.checks.system.CapabilityToken.can_debug t ⦃ _ => True ⦄ := by
  obtain ⟨b, hb⟩ := is_valid_ok t clock
  unfold syscall.caps.checks.system.CapabilityToken.can_debug
  simp only [grants_spec, bind_tc_ok]
  repeat' split
  all_goals first | (simp [hb]; done) | (step*; done) | (simp [hb]; cases b <;> simp <;> step*)

@[step]
theorem syscall_caps_checks_system_CapabilityToken_can_admin_never_fails (t : Token) (clock : Clock) :
    syscall.caps.checks.system.CapabilityToken.can_admin t ⦃ _ => True ⦄ := by
  obtain ⟨b, hb⟩ := is_valid_ok t clock
  unfold syscall.caps.checks.system.CapabilityToken.can_admin
  simp only [grants_spec, bind_tc_ok]
  repeat' split
  all_goals first | (simp [hb]; done) | (step*; done) | (simp [hb]; cases b <;> simp <;> step*)

@[step]
theorem syscall_caps_checks_system_CapabilityToken_can_acpi_owner_never_fails (t : Token) (clock : Clock) :
    syscall.caps.checks.system.CapabilityToken.can_acpi_owner t ⦃ _ => True ⦄ := by
  obtain ⟨b, hb⟩ := is_valid_ok t clock
  unfold syscall.caps.checks.system.CapabilityToken.can_acpi_owner
  simp only [grants_spec, bind_tc_ok]
  repeat' split
  all_goals first | (simp [hb]; done) | (step*; done) | (simp [hb]; cases b <;> simp <;> step*)

@[step]
theorem syscall_caps_checks_system_CapabilityToken_can_policy_push_never_fails (t : Token) (clock : Clock) :
    syscall.caps.checks.system.CapabilityToken.can_policy_push t ⦃ _ => True ⦄ := by
  obtain ⟨b, hb⟩ := is_valid_ok t clock
  unfold syscall.caps.checks.system.CapabilityToken.can_policy_push
  simp only [grants_spec, bind_tc_ok]
  repeat' split
  all_goals first | (simp [hb]; done) | (step*; done) | (simp [hb]; cases b <;> simp <;> step*)

@[step]
theorem syscall_caps_checks_system_CapabilityToken_can_power_control_never_fails (t : Token) (clock : Clock) :
    syscall.caps.checks.system.CapabilityToken.can_power_control t ⦃ _ => True ⦄ := by
  obtain ⟨b, hb⟩ := is_valid_ok t clock
  unfold syscall.caps.checks.system.CapabilityToken.can_power_control
  simp only [grants_spec, bind_tc_ok]
  repeat' split
  all_goals first | (simp [hb]; done) | (step*; done) | (simp [hb]; cases b <;> simp <;> step*)

@[step]
theorem syscall_caps_checks_system_CapabilityToken_can_local_sign_never_fails (t : Token) (clock : Clock) :
    syscall.caps.checks.system.CapabilityToken.can_local_sign t ⦃ _ => True ⦄ := by
  obtain ⟨b, hb⟩ := is_valid_ok t clock
  unfold syscall.caps.checks.system.CapabilityToken.can_local_sign
  simp only [grants_spec, bind_tc_ok]
  repeat' split
  all_goals first | (simp [hb]; done) | (step*; done) | (simp [hb]; cases b <;> simp <;> step*)

@[step]
theorem syscall_caps_checks_system_CapabilityToken_can_app_install_never_fails (t : Token) (clock : Clock) :
    syscall.caps.checks.system.CapabilityToken.can_app_install t ⦃ _ => True ⦄ := by
  obtain ⟨b, hb⟩ := is_valid_ok t clock
  unfold syscall.caps.checks.system.CapabilityToken.can_app_install
  simp only [grants_spec, bind_tc_ok]
  repeat' split
  all_goals first | (simp [hb]; done) | (step*; done) | (simp [hb]; cases b <;> simp <;> step*)

@[step]
theorem syscall_caps_checks_system_CapabilityToken_can_attest_read_never_fails (t : Token) (clock : Clock) :
    syscall.caps.checks.system.CapabilityToken.can_attest_read t ⦃ _ => True ⦄ := by
  obtain ⟨b, hb⟩ := is_valid_ok t clock
  unfold syscall.caps.checks.system.CapabilityToken.can_attest_read
  simp only [grants_spec, bind_tc_ok]
  repeat' split
  all_goals first | (simp [hb]; done) | (step*; done) | (simp [hb]; cases b <;> simp <;> step*)

@[step]
theorem syscall_caps_checks_system_CapabilityToken_can_attest_doc_never_fails (t : Token) (clock : Clock) :
    syscall.caps.checks.system.CapabilityToken.can_attest_doc t ⦃ _ => True ⦄ := by
  obtain ⟨b, hb⟩ := is_valid_ok t clock
  unfold syscall.caps.checks.system.CapabilityToken.can_attest_doc
  simp only [grants_spec, bind_tc_ok]
  repeat' split
  all_goals first | (simp [hb]; done) | (step*; done) | (simp [hb]; cases b <;> simp <;> step*)

@[step]
theorem syscall_caps_checks_system_CapabilityToken_can_store_write_never_fails (t : Token) (clock : Clock) :
    syscall.caps.checks.system.CapabilityToken.can_store_write t ⦃ _ => True ⦄ := by
  obtain ⟨b, hb⟩ := is_valid_ok t clock
  unfold syscall.caps.checks.system.CapabilityToken.can_store_write
  simp only [grants_spec, bind_tc_ok]
  repeat' split
  all_goals first | (simp [hb]; done) | (step*; done) | (simp [hb]; cases b <;> simp <;> step*)

@[step]
theorem syscall_caps_checks_system_CapabilityToken_can_foreign_exec_never_fails (t : Token) (clock : Clock) :
    syscall.caps.checks.system.CapabilityToken.can_foreign_exec t ⦃ _ => True ⦄ := by
  obtain ⟨b, hb⟩ := is_valid_ok t clock
  unfold syscall.caps.checks.system.CapabilityToken.can_foreign_exec
  simp only [grants_spec, bind_tc_ok]
  repeat' split
  all_goals first | (simp [hb]; done) | (step*; done) | (simp [hb]; cases b <;> simp <;> step*)

@[step]
theorem syscall_caps_checks_system_CapabilityToken_can_stream_import_never_fails (t : Token) (clock : Clock) :
    syscall.caps.checks.system.CapabilityToken.can_stream_import t ⦃ _ => True ⦄ := by
  obtain ⟨b, hb⟩ := is_valid_ok t clock
  unfold syscall.caps.checks.system.CapabilityToken.can_stream_import
  simp only [grants_spec, bind_tc_ok]
  repeat' split
  all_goals first | (simp [hb]; done) | (step*; done) | (simp [hb]; cases b <;> simp <;> step*)

@[step]
theorem syscall_caps_checks_system_CapabilityToken_can_user_files_never_fails (t : Token) (clock : Clock) :
    syscall.caps.checks.system.CapabilityToken.can_user_files t ⦃ _ => True ⦄ := by
  obtain ⟨b, hb⟩ := is_valid_ok t clock
  unfold syscall.caps.checks.system.CapabilityToken.can_user_files
  simp only [grants_spec, bind_tc_ok]
  repeat' split
  all_goals first | (simp [hb]; done) | (step*; done) | (simp [hb]; cases b <;> simp <;> step*)

@[step]
theorem syscall_caps_checks_system_CapabilityToken_can_device_secret_never_fails (t : Token) (clock : Clock) :
    syscall.caps.checks.system.CapabilityToken.can_device_secret t ⦃ _ => True ⦄ := by
  obtain ⟨b, hb⟩ := is_valid_ok t clock
  unfold syscall.caps.checks.system.CapabilityToken.can_device_secret
  simp only [grants_spec, bind_tc_ok]
  repeat' split
  all_goals first | (simp [hb]; done) | (step*; done) | (simp [hb]; cases b <;> simp <;> step*)

@[step]
theorem syscall_caps_checks_system_CapabilityToken_can_enrol_never_fails (t : Token) (clock : Clock) :
    syscall.caps.checks.system.CapabilityToken.can_enrol t ⦃ _ => True ⦄ := by
  obtain ⟨b, hb⟩ := is_valid_ok t clock
  unfold syscall.caps.checks.system.CapabilityToken.can_enrol
  simp only [grants_spec, bind_tc_ok]
  repeat' split
  all_goals first | (simp [hb]; done) | (step*; done) | (simp [hb]; cases b <;> simp <;> step*)

@[step]
theorem syscall_caps_checks_system_CapabilityToken_can_network_never_fails (t : Token) (clock : Clock) :
    syscall.caps.checks.system.CapabilityToken.can_network t ⦃ _ => True ⦄ := by
  obtain ⟨b, hb⟩ := is_valid_ok t clock
  unfold syscall.caps.checks.system.CapabilityToken.can_network
  simp only [grants_spec, bind_tc_ok]
  repeat' split
  all_goals first | (simp [hb]; done) | (step*; done) | (simp [hb]; cases b <;> simp <;> step*)

@[step]
theorem capabilities_token_types_authority_broker_CapabilityToken_can_input_consumer_never_fails (t : Token) (clock : Clock) :
    capabilities.token.types.authority_broker.CapabilityToken.can_input_consumer t ⦃ _ => True ⦄ := by
  obtain ⟨b, hb⟩ := is_valid_ok t clock
  unfold capabilities.token.types.authority_broker.CapabilityToken.can_input_consumer
  simp only [grants_spec, bind_tc_ok]
  repeat' split
  all_goals first | (simp [hb]; done) | (step*; done) | (simp [hb]; cases b <;> simp <;> step*)

@[step]
theorem syscall_caps_checks_thread_redirect_CapabilityToken_can_thread_redirect_never_fails (t : Token)
    (clock : Clock) :
    syscall.caps.checks.thread_redirect.CapabilityToken.can_thread_redirect t ⦃ _ => True ⦄ := by
  obtain ⟨b, hb⟩ := is_valid_ok t clock
  unfold syscall.caps.checks.thread_redirect.CapabilityToken.can_thread_redirect
  simp only [grants_spec, bind_tc_ok]
  repeat' split
  all_goals first | (simp [hb]; done) | (step*; done) | (simp [hb]; cases b <;> simp <;> step*)

set_option maxHeartbeats 4000000 in
@[step]
theorem admin_check_never_fails (t : Token) (n : Sys) (clock : Clock) :
    syscall.contract.cap_table.admin.check t n ⦃ _ => True ⦄ := by
  induction n <;> (simp only [lift, syscall.contract.cap_table.admin.check]) <;> step*

set_option maxHeartbeats 4000000 in
@[step]
theorem crypto_check_never_fails (t : Token) (n : Sys) (clock : Clock) :
    syscall.contract.cap_table.crypto.check t n ⦃ _ => True ⦄ := by
  induction n <;> (simp only [lift, syscall.contract.cap_table.crypto.check]) <;> step*

set_option maxHeartbeats 4000000 in
@[step]
theorem graphics_check_never_fails (t : Token) (n : Sys) (clock : Clock) :
    syscall.contract.cap_table.graphics.check t n ⦃ _ => True ⦄ := by
  induction n <;> (simp only [lift, syscall.contract.cap_table.graphics.check]) <;> step*

set_option maxHeartbeats 4000000 in
@[step]
theorem mk_check_never_fails (t : Token) (n : Sys) (clock : Clock) :
    syscall.contract.cap_table.mk.check t n ⦃ _ => True ⦄ := by
  induction n <;> (simp only [lift, syscall.contract.cap_table.mk.check]) <;> step*

set_option maxHeartbeats 4000000 in
@[step]
theorem mk_device_check_never_fails (t : Token) (n : Sys) (clock : Clock) :
    syscall.contract.cap_table.mk_device.check t n ⦃ _ => True ⦄ := by
  induction n <;> (simp only [lift, syscall.contract.cap_table.mk_device.check]) <;> step*

set_option maxHeartbeats 4000000 in
@[step]
theorem mk_ipc_check_never_fails (t : Token) (n : Sys) (clock : Clock) :
    syscall.contract.cap_table.mk_ipc.check t n ⦃ _ => True ⦄ := by
  induction n <;> (simp only [lift, syscall.contract.cap_table.mk_ipc.check]) <;> step*

set_option maxHeartbeats 4000000 in
@[step]
theorem mk_platform_check_never_fails (t : Token) (n : Sys) (clock : Clock) :
    syscall.contract.cap_table.mk_platform.check t n ⦃ _ => True ⦄ := by
  induction n <;> (simp only [lift, syscall.contract.cap_table.mk_platform.check]) <;> step*

set_option maxHeartbeats 4000000 in
@[step]
theorem mk_proc_check_never_fails (t : Token) (n : Sys) (clock : Clock) :
    syscall.contract.cap_table.mk_proc.check t n ⦃ _ => True ⦄ := by
  induction n <;> (simp only [lift, syscall.contract.cap_table.mk_proc.check]) <;> step*

set_option maxHeartbeats 4000000 in
@[step]
theorem mk_surface_check_never_fails (t : Token) (n : Sys) (clock : Clock) :
    syscall.contract.cap_table.mk_surface.check t n ⦃ _ => True ⦄ := by
  induction n <;> (simp only [lift, syscall.contract.cap_table.mk_surface.check]) <;> step*

set_option maxHeartbeats 4000000 in
@[step]
theorem mk_trust_check_never_fails (t : Token) (n : Sys) (launcher : Bool) (clock : Clock) :
    syscall.contract.cap_table.mk_trust.check t n launcher ⦃ _ => True ⦄ := by
  induction n <;> (simp only [lift, syscall.contract.cap_table.mk_trust.check]) <;> step*

@[step]
theorem or_else_never_fails {T F : Type} (inst : core.ops.function.FnOnce F Unit (Option T))
    (o : Option T) (f : F) (h : inst.call_once f () ⦃ _ => True ⦄) :
    core.option.Option.or_else inst o f ⦃ _ => True ⦄ := by
  match o with
  | some _ => simp [core.option.Option.or_else]
  | none => simp [core.option.Option.or_else, h]

@[step]
theorem is_allowed_closure_never_fails (c : syscall.contract.cap_table.is_allowed.closure) (clock : Clock) :
    syscall.contract.cap_table.is_allowed.closure.Insts.CoreOpsFunctionFnOnceTupleOptionBool.call_once c () ⦃ _ => True ⦄ := by
  exact admin_check_never_fails c.1 c.2 clock

@[step]
theorem is_allowed_closure_1_never_fails (c : syscall.contract.cap_table.is_allowed.closure_1) (clock : Clock) :
    syscall.contract.cap_table.is_allowed.closure_1.Insts.CoreOpsFunctionFnOnceTupleOptionBool.call_once c () ⦃ _ => True ⦄ := by
  exact mk_check_never_fails c.1 c.2 clock

@[step]
theorem is_allowed_closure_2_never_fails (c : syscall.contract.cap_table.is_allowed.closure_2) (clock : Clock) :
    syscall.contract.cap_table.is_allowed.closure_2.Insts.CoreOpsFunctionFnOnceTupleOptionBool.call_once c () ⦃ _ => True ⦄ := by
  exact mk_proc_check_never_fails c.1 c.2 clock

@[step]
theorem is_allowed_closure_3_never_fails (c : syscall.contract.cap_table.is_allowed.closure_3) (clock : Clock) :
    syscall.contract.cap_table.is_allowed.closure_3.Insts.CoreOpsFunctionFnOnceTupleOptionBool.call_once c () ⦃ _ => True ⦄ := by
  exact mk_ipc_check_never_fails c.1 c.2 clock

@[step]
theorem is_allowed_closure_4_never_fails (c : syscall.contract.cap_table.is_allowed.closure_4) (clock : Clock) :
    syscall.contract.cap_table.is_allowed.closure_4.Insts.CoreOpsFunctionFnOnceTupleOptionBool.call_once c () ⦃ _ => True ⦄ := by
  exact mk_device_check_never_fails c.1 c.2 clock

@[step]
theorem is_allowed_closure_5_never_fails (c : syscall.contract.cap_table.is_allowed.closure_5) (clock : Clock) :
    syscall.contract.cap_table.is_allowed.closure_5.Insts.CoreOpsFunctionFnOnceTupleOptionBool.call_once c () ⦃ _ => True ⦄ := by
  exact mk_platform_check_never_fails c.1 c.2 clock

@[step]
theorem is_allowed_closure_6_never_fails (c : syscall.contract.cap_table.is_allowed.closure_6) (clock : Clock) :
    syscall.contract.cap_table.is_allowed.closure_6.Insts.CoreOpsFunctionFnOnceTupleOptionBool.call_once c () ⦃ _ => True ⦄ := by
  exact mk_trust_check_never_fails c.1 c.2.1 c.2.2 clock

@[step]
theorem is_allowed_closure_7_never_fails (c : syscall.contract.cap_table.is_allowed.closure_7) (clock : Clock) :
    syscall.contract.cap_table.is_allowed.closure_7.Insts.CoreOpsFunctionFnOnceTupleOptionBool.call_once c () ⦃ _ => True ⦄ := by
  exact mk_surface_check_never_fails c.1 c.2 clock

@[step]
theorem is_allowed_closure_8_never_fails (c : syscall.contract.cap_table.is_allowed.closure_8) (clock : Clock) :
    syscall.contract.cap_table.is_allowed.closure_8.Insts.CoreOpsFunctionFnOnceTupleOptionBool.call_once c () ⦃ _ => True ⦄ := by
  exact graphics_check_never_fails c.1 c.2 clock

set_option maxHeartbeats 4000000 in
@[step]
theorem cap_table_is_allowed_never_fails (t : Token) (n : Sys) (launcher : Bool) (clock : Clock) :
    syscall.contract.cap_table.is_allowed t n launcher ⦃ _ => True ⦄ := by
  unfold syscall.contract.cap_table.is_allowed
  step* <;> simp only [syscall.contract.cap_table.is_allowed.closure.Insts.CoreOpsFunctionFnOnceTupleOptionBool,
    syscall.contract.cap_table.is_allowed.closure_1.Insts.CoreOpsFunctionFnOnceTupleOptionBool,
    syscall.contract.cap_table.is_allowed.closure_2.Insts.CoreOpsFunctionFnOnceTupleOptionBool,
    syscall.contract.cap_table.is_allowed.closure_3.Insts.CoreOpsFunctionFnOnceTupleOptionBool,
    syscall.contract.cap_table.is_allowed.closure_4.Insts.CoreOpsFunctionFnOnceTupleOptionBool,
    syscall.contract.cap_table.is_allowed.closure_5.Insts.CoreOpsFunctionFnOnceTupleOptionBool,
    syscall.contract.cap_table.is_allowed.closure_6.Insts.CoreOpsFunctionFnOnceTupleOptionBool,
    syscall.contract.cap_table.is_allowed.closure_7.Insts.CoreOpsFunctionFnOnceTupleOptionBool,
    syscall.contract.cap_table.is_allowed.closure_8.Insts.CoreOpsFunctionFnOnceTupleOptionBool] <;> step*

theorem is_allowed_never_fails (t : Token) (n : Sys) (launcher : Bool) (clock : Clock) :
    syscall.contract.is_allowed t n launcher ⦃ _ => True ⦄ := by
  unfold syscall.contract.is_allowed
  step*

#print axioms eq_never_fails
#print axioms grants_never_fails
#print axioms grants_all_never_fails
#print axioms has_any_permission_never_fails
#print axioms not_expired_ok
#print axioms not_expired_never_fails
#print axioms is_valid_ok
#print axioms is_valid_never_fails
#print axioms is_valid_no_expiry_never_fails
#print axioms syscall_caps_checks_system_CapabilityToken_reaches_network_never_fails
#print axioms capabilities_token_types_authority_admin_CapabilityToken_can_device_enum_never_fails
#print axioms capabilities_token_types_authority_admin_CapabilityToken_can_set_time_never_fails
#print axioms capabilities_token_types_authority_admin_CapabilityToken_can_spawn_window_never_fails
#print axioms capabilities_token_types_authority_admin_CapabilityToken_can_enrol_dev_root_never_fails
#print axioms capabilities_token_types_authority_broker_CapabilityToken_can_driver_never_fails
#print axioms capabilities_token_types_authority_broker_CapabilityToken_can_mmio_never_fails
#print axioms capabilities_token_types_authority_broker_CapabilityToken_can_irq_never_fails
#print axioms capabilities_token_types_authority_broker_CapabilityToken_can_dma_never_fails
#print axioms capabilities_token_types_authority_broker_CapabilityToken_can_pio_never_fails
#print axioms capabilities_token_types_authority_broker_CapabilityToken_can_input_source_never_fails
#print axioms syscall_caps_checks_drive_CapabilityToken_can_drive_read_never_fails
#print axioms syscall_caps_checks_drive_CapabilityToken_can_drive_proof_never_fails
#print axioms syscall_caps_checks_fs_CapabilityToken_can_open_files_never_fails
#print axioms syscall_caps_checks_graphics_CapabilityToken_can_display_query_never_fails
#print axioms syscall_caps_checks_graphics_CapabilityToken_can_surface_create_never_fails
#print axioms syscall_caps_checks_graphics_CapabilityToken_can_surface_map_never_fails
#print axioms syscall_caps_checks_graphics_CapabilityToken_can_present_never_fails
#print axioms syscall_caps_checks_hardware_CapabilityToken_can_crypto_never_fails
#print axioms syscall_caps_checks_hardware_CapabilityToken_can_install_source_never_fails
#print axioms syscall_caps_checks_install_status_CapabilityToken_can_app_install_status_never_fails
#print axioms syscall_caps_checks_ipc_CapabilityToken_can_ipc_never_fails
#print axioms syscall_caps_checks_memory_CapabilityToken_can_allocate_memory_never_fails
#print axioms syscall_caps_checks_memory_CapabilityToken_can_deallocate_memory_never_fails
#print axioms syscall_caps_checks_memory_CapabilityToken_can_protect_memory_never_fails
#print axioms syscall_caps_checks_system_CapabilityToken_can_debug_never_fails
#print axioms syscall_caps_checks_system_CapabilityToken_can_admin_never_fails
#print axioms syscall_caps_checks_system_CapabilityToken_can_acpi_owner_never_fails
#print axioms syscall_caps_checks_system_CapabilityToken_can_policy_push_never_fails
#print axioms syscall_caps_checks_system_CapabilityToken_can_power_control_never_fails
#print axioms syscall_caps_checks_system_CapabilityToken_can_local_sign_never_fails
#print axioms syscall_caps_checks_system_CapabilityToken_can_app_install_never_fails
#print axioms syscall_caps_checks_system_CapabilityToken_can_attest_read_never_fails
#print axioms syscall_caps_checks_system_CapabilityToken_can_attest_doc_never_fails
#print axioms syscall_caps_checks_system_CapabilityToken_can_store_write_never_fails
#print axioms syscall_caps_checks_system_CapabilityToken_can_foreign_exec_never_fails
#print axioms syscall_caps_checks_system_CapabilityToken_can_stream_import_never_fails
#print axioms syscall_caps_checks_system_CapabilityToken_can_user_files_never_fails
#print axioms syscall_caps_checks_system_CapabilityToken_can_device_secret_never_fails
#print axioms syscall_caps_checks_system_CapabilityToken_can_enrol_never_fails
#print axioms syscall_caps_checks_system_CapabilityToken_can_network_never_fails
#print axioms syscall_caps_checks_thread_redirect_CapabilityToken_can_thread_redirect_never_fails
#print axioms capabilities_token_types_authority_broker_CapabilityToken_can_input_consumer_never_fails
#print axioms admin_check_never_fails
#print axioms crypto_check_never_fails
#print axioms graphics_check_never_fails
#print axioms mk_check_never_fails
#print axioms mk_device_check_never_fails
#print axioms mk_ipc_check_never_fails
#print axioms mk_platform_check_never_fails
#print axioms mk_proc_check_never_fails
#print axioms mk_surface_check_never_fails
#print axioms mk_trust_check_never_fails
#print axioms or_else_never_fails
#print axioms is_allowed_closure_never_fails
#print axioms is_allowed_closure_1_never_fails
#print axioms is_allowed_closure_2_never_fails
#print axioms is_allowed_closure_3_never_fails
#print axioms is_allowed_closure_4_never_fails
#print axioms is_allowed_closure_5_never_fails
#print axioms is_allowed_closure_6_never_fails
#print axioms is_allowed_closure_7_never_fails
#print axioms is_allowed_closure_8_never_fails
#print axioms cap_table_is_allowed_never_fails
#print axioms is_allowed_never_fails

end NonosExtraction.CapTableNeverFailsRefinement

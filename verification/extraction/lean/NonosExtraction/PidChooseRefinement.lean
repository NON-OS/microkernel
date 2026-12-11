/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**A chosen PID is nonzero and free.** `choose_pid` of
src/process/core/table/pid_alloc.rs, as Aeneas extracted it
(ModProcessCoreTablePidAlloc), never fails, and when it returns
`some (pid, next)` the PID is nonzero, the counter `next` is nonzero, and
the predicate `is_active` answered `false` for that PID.
`allocate_tid` of src/process/core/table/pid.rs passes `pid_taken`, which
reports a PID present in the process table or in the held capability
table, so the PID it hands out is absent from both. The premise `hcall`
states that the predicate returns.
-/
import NonosExtraction.ModProcessCoreTablePidAlloc.Funs
import NonosExtraction.Std.Tactic
open Aeneas Aeneas.Std Result
set_option maxHeartbeats 1000000
open nonos_m_process_core_table_pid_alloc
namespace NonosExtraction.PidChoose

/-- What a returned pair satisfies. -/
def Chosen {T : Type} (inst : core.ops.function.Fn T Std.U32 Bool) (is_active : T)
    (r : Option (Std.U32 × Std.U32)) : Prop :=
  ∀ pid next, r = some (pid, next) →
    pid.val ≠ 0 ∧ next.val ≠ 0 ∧ inst.call is_active pid = ok false

theorem choose_pid_loop_spec {T : Type} (inst : core.ops.function.Fn T Std.U32 Bool)
    (is_active : T) (hcall : ∀ p, ∃ b, inst.call is_active p = ok b)
    (iter : core.ops.range.Range Std.U32) (current : Std.U32) :
    process.core.table.pid_alloc.choose_pid_loop inst iter current is_active
      ⦃ r => Chosen inst is_active r ⦄ := by
  unfold process.core.table.pid_alloc.choose_pid_loop
  apply loop.spec_decr_nat
    (fun (x : core.ops.range.Range Std.U32 × Std.U32) => x.1.end.val - x.1.start.val)
    (fun x => x.1.end = iter.end)
  case hInv => rfl
  case hBody =>
    intro x hinv
    obtain ⟨it, cur⟩ := x
    simp only at hinv ⊢
    unfold process.core.table.pid_alloc.choose_pid_loop.body
    by_cases hlt : it.start.val < it.end.val
    · apply WP.spec_bind
        (core.iter.range.IteratorRange.next_UScalar_some_spec
          (fun _ => rfl) (fun _ _ => rfl) it hlt)
      rintro ⟨o, it1⟩ ⟨ho, hs, he⟩
      simp only [ho]
      step*
      · simp [core.num.U32.MAX, U32.rMax]
      obtain ⟨n, hn, hn0⟩ : ∃ n : Std.U32,
          (if cur ≥ i then ok 1#u32 else cur + 1#u32) = ok n ∧ n.val ≠ 0 := by
        by_cases hc : cur ≥ i
        · exact ⟨1#u32, by simp [hc], by decide⟩
        · obtain ⟨v, hv, hvv⟩ := WP.spec_imp_exists
            (UScalar.add_spec (x := cur) (y := 1#u32) (by scalar_tac))
          exact ⟨v, by simp [hc, hv], by scalar_tac⟩
      obtain ⟨p, hp, hp0⟩ : ∃ p : Std.U32,
          (if cur = 0#u32 then ok 1#u32 else ok cur) = ok p ∧ p.val ≠ 0 := by
        by_cases hz : cur = 0#u32
        · exact ⟨1#u32, by simp [hz], by decide⟩
        · exact ⟨cur, by simp [hz], fun h => hz (by scalar_tac)⟩
      obtain ⟨b, hb⟩ := hcall p
      rw [hn, bind_tc_ok, hp, bind_tc_ok, hb, bind_tc_ok]
      cases b
      · simp [Chosen, hn0, hp0, hb]
      · simp only [↓reduceIte, WP.spec_ok]
        refine ⟨by rw [he, hinv], ?_⟩
        have h1 : it1.end.val = it.end.val := by rw [he]
        omega
    · apply WP.spec_bind
        (core.iter.range.IteratorRange.next_UScalar_none_spec
          (fun _ _ => rfl) it (by omega))
      rintro ⟨o, it1⟩ ⟨ho, _⟩
      simp [ho, Chosen]

theorem choose_pid_spec {T : Type} (inst : core.ops.function.Fn T Std.U32 Bool)
    (is_active : T) (hcall : ∀ p, ∃ b, inst.call is_active p = ok b) (current : Std.U32) :
    process.core.table.pid_alloc.choose_pid inst current is_active
      ⦃ r => Chosen inst is_active r ⦄ :=
  choose_pid_loop_spec inst is_active hcall _ current

end NonosExtraction.PidChoose

#print axioms NonosExtraction.PidChoose.choose_pid_spec

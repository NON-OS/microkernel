/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**Copy and Mint refine `Formal.Cap.Step.copy` and `.mint`** (`copy_refines`,
`mint_refines`),
on the extracted code of `src/capabilities/core/derive.rs`: when `derive`
answers `Ok`, the specification takes the matching step from the abstract
state before to the abstract state after; on any error nothing changed. The
hypotheses only fix names: tables of at most 4,096 slots, as the platform
`slots`; kinds 3 and 4 as endpoint and notification (`KindsNamed`); the
platform `classOf` agreeing with the class each capability carries
(`ClassesNamed`); and a running thread acting on the table of the caller.
-/

import NonosExtraction.CapCoreDerivePostRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

def KindsNamed (kd : Std.U8 → Formal.Cap.Kind) : Prop :=
  kd capabilities.core.types.KIND_ENDPOINT = .endpoint ∧
    kd capabilities.core.types.KIND_NOTIFICATION = .notification

def ClassesNamed (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (t : Tables) : Prop :=
  ∀ y (k : Cap), cell t y = some k → P.classOf k.object.val (kd k.kind) = k.class.val

theorem okB_facts {t : Tables} {pid h : Std.U32} (hrow : ∀ T ∈ t.val, T.slots.length ≤ 4096)
    (hok : okB t pid h = true) : liveN t pid.val = true ∧ 0 < h.val ∧ h.val < 4096 := by
  unfold okB at hok
  cases e : t.val[pid.val]? with
  | none => rw [e] at hok; cases hok
  | some T =>
    rw [e] at hok
    simp only [Bool.and_eq_true, bne_iff_ne, ne_eq, decide_eq_true_eq] at hok
    have hT := hrow T (List.mem_of_getElem? e)
    obtain ⟨⟨hl0, h0⟩, hlt⟩ := hok
    have h0' : h.val ≠ 0 := by simpa using h0
    have hlt' : h.val < T.slots.length := by simpa using hlt
    refine ⟨?_, by omega, by omega⟩
    have hb32 : pid.val < 2 ^ 32 := by scalar_tac
    unfold liveN; rw [if_pos hb32, e]; exact hl0

theorem maskOf_abs (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St) (t : Tables)
    (c : Std.U64) (p : Nat) (hl : liveN t p = true) :
    (abs kd base t c).maskOf p = some (maskN t p) := by
  unfold Formal.Cap.St.maskOf abs; simp [hl]

theorem checked_add_some {c n : Std.U64} (h : U64.checked_add c 1#u64 = some n) :
    n.val = c.val + 1 := by
  have := U64.checked_add_bv_spec c 1#u64
  rw [h] at this
  simpa using this.2.1

theorem copy_refines (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (t : Tables) (clock : Std.U64) (c hs hd : Std.U32) (rights : Std.U16)
    (hslots : P.slots = 4096) (hrow : ∀ T ∈ t.val, T.slots.length ≤ 4096)
    (hcls : ClassesNamed P kd t)
    (hacts : Formal.Cap.Acts (abs kd base t clock) c.val) :
    capabilities.core.derive.derive t clock c hs hd rights none ⦃ r =>
      (r.1 = .Ok () → Formal.Cap.StepAs P (abs kd base t clock) (abs kd base r.2.1 r.2.2)
        (.copy c.val hs.val hd.val rights.val)) ∧ (r.1 ≠ .Ok () → r.2 = (t, clock)) ⦄ := by
  unfold capabilities.core.derive.derive
  simp only [handle_ok_spec, get_spec, bind_tc_ok, lift]
  split
  · rename_i hos
    split
    · rename_i hod
      split
      · simp
      · rename_i hne
        split
        · simp
        · rename_i k hk
          split
          · simp
          · rename_i hdn
            step with admits_has t c k.class
            split
            · rename_i hadm
              have hA := b3_post hadm
              have hokd := okB_facts hrow hod
              have hdnone : cell t ⟨c, hd⟩ = none := by
                cases e : cell t ⟨c, hd⟩
                · rfl
                · rw [e] at hdn; simp at hdn
              have hlook : (abs kd base t clock).lookup ⟨c.val, hs.val⟩ = some (absCap kd k) := by
                have := lookup_abs_slot kd base t clock ⟨c, hs⟩; rw [hk] at this; exact this
              have hlands : Formal.Cap.Lands P (abs kd base t clock) ⟨c.val, hd.val⟩
                  (P.classOf (absCap kd k).obj (absCap kd k).kind) := by
                have h4 : hd.val < P.slots := by rw [hslots]; exact hokd.2.2
                refine ⟨maskN t c.val, maskOf_abs kd base t clock _ hA.1, hokd.2.1, h4, ?_, ?_⟩
                · have := lookup_abs_slot kd base t clock ⟨c, hd⟩; rw [hdnone] at this; exact this
                · show Formal.has (maskN t c.val) (P.classOf k.object.val (kd k.kind)) = true
                  rw [hcls ⟨c, hs⟩ k hk]; exact hA.2
              split
              · simp
              · rename_i hgrow
                have hz : (rights &&& ~~~k.rights).val = 0 := by
                  have := hgrow; simp at this ⊢; exact this
                have hw := within_of_and_not rights k.rights hz
                split
                · simp
                · rename_i n hn
                  simp only [put_spec]
                  refine ⟨fun _ => ?_, fun h => absurd rfl h⟩
                  have e := abs_derive kd base t clock n ⟨c, hs⟩ ⟨c, hd⟩ k rights k.badge hod
                    (checked_add_some hn)
                  simp only [derived] at e
                  rw [e]
                  exact Formal.Cap.StepAs.copy _ c.val hs.val _ hd.val _ hlook hw hlands hacts
            · simp
    · simp
  · simp

theorem mint_refines (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (t : Tables) (clock : Std.U64) (c hs hd : Std.U32) (rights : Std.U16)
    (b : Std.U64)
    (hslots : P.slots = 4096) (hrow : ∀ T ∈ t.val, T.slots.length ≤ 4096)
    (hcls : ClassesNamed P kd t) (hkd : KindsNamed kd)
    (hacts : Formal.Cap.Acts (abs kd base t clock) c.val) :
    capabilities.core.derive.derive t clock c hs hd rights (some b) ⦃ r =>
      (r.1 = .Ok () → Formal.Cap.StepAs P (abs kd base t clock) (abs kd base r.2.1 r.2.2)
        (.mint c.val hs.val hd.val rights.val b.val)) ∧ (r.1 ≠ .Ok () → r.2 = (t, clock)) ⦄ := by
  unfold capabilities.core.derive.derive
  simp only [handle_ok_spec, get_spec, bind_tc_ok, lift]
  split
  · rename_i hos
    split
    · rename_i hod
      split
      · simp
      · rename_i hne
        split
        · simp
        · rename_i k hk
          split
          · simp
          · rename_i hdn
            step with admits_has t c k.class
            split
            · rename_i hadm
              have hA := b3_post hadm
              have hokd := okB_facts hrow hod
              have hdnone : cell t ⟨c, hd⟩ = none := by
                cases e : cell t ⟨c, hd⟩
                · rfl
                · rw [e] at hdn; simp at hdn
              have hlook : (abs kd base t clock).lookup ⟨c.val, hs.val⟩ = some (absCap kd k) := by
                have := lookup_abs_slot kd base t clock ⟨c, hs⟩; rw [hk] at this; exact this
              have hlands : Formal.Cap.Lands P (abs kd base t clock) ⟨c.val, hd.val⟩
                  (P.classOf (absCap kd k).obj (absCap kd k).kind) := by
                have h4 : hd.val < P.slots := by rw [hslots]; exact hokd.2.2
                refine ⟨maskN t c.val, maskOf_abs kd base t clock _ hA.1, hokd.2.1, h4, ?_, ?_⟩
                · have := lookup_abs_slot kd base t clock ⟨c, hd⟩; rw [hdnone] at this; exact this
                · show Formal.has (maskN t c.val) (P.classOf k.object.val (kd k.kind)) = true
                  rw [hcls ⟨c, hs⟩ k hk]; exact hA.2
              split
              · simp
              · rename_i hgrow
                have hz : (rights &&& ~~~k.rights).val = 0 := by
                  have := hgrow; simp at this ⊢; exact this
                have hw := within_of_and_not rights k.rights hz
                have hfin : ∀ (hkind : k.kind = capabilities.core.types.KIND_ENDPOINT ∨
                    k.kind = capabilities.core.types.KIND_NOTIFICATION) (hb0 : k.badge = 0#u64),
                    (match U64.checked_add clock 1#u64 with
                    | none => ok (core.result.Result.Err
                        capabilities.core.types.CapError.ClockExhausted, t, clock)
                    | some n => do
                      let tables1 ← capabilities.core.slot.put t { pid := c, handle := hd }
                        (some (derived k rights b ⟨c, hs⟩ clock))
                      ok (core.result.Result.Ok (), tables1, n)) ⦃ r =>
                      (r.1 = .Ok () → Formal.Cap.StepAs P (abs kd base t clock) (abs kd base r.2.1
                        r.2.2) (.mint c.val hs.val hd.val rights.val b.val)) ∧ (r.1 ≠ .Ok () → r.2 = (t, clock)) ⦄ := by
                  intro hkind hb0
                  split
                  · simp
                  · rename_i n hn
                    simp only [put_spec]
                    refine ⟨fun _ => ?_, fun h => absurd rfl h⟩
                    have e := abs_derive kd base t clock n ⟨c, hs⟩ ⟨c, hd⟩ k rights b hod
                      (checked_add_some hn)
                    rw [e]
                    have hk' : (absCap kd k).kind = .endpoint ∨ (absCap kd k).kind = .notification := by
                      simp only [absCap]
                      rcases hkind with h | h <;> rw [h]
                      · exact Or.inl hkd.1
                      · exact Or.inr hkd.2
                    have hb0' : (absCap kd k).badge = 0 := by simp [absCap, hb0]
                    exact Formal.Cap.StepAs.mint _ c.val hs.val _ hd.val _ b.val hlook hw hk' hb0' hlands hacts
                split
                · rename_i hne
                  split
                  · simp
                  · rename_i hnn
                    split
                    · simp
                    · rename_i hb
                      exact hfin (Or.inr (UScalar.eq_of_val_eq (by simpa using hnn)))
                        (UScalar.eq_of_val_eq (by simpa using hb))
                · rename_i he
                  split
                  · simp
                  · rename_i hb
                    exact hfin (Or.inl (UScalar.eq_of_val_eq (by simpa using he)))
                      (UScalar.eq_of_val_eq (by simpa using hb))
            · simp
    · simp
  · simp

end NonosExtraction.CapCoreView

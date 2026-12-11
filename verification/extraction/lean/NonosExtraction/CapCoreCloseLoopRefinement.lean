/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**`close` Delete loop as a chain of specification steps**, on the
extracted `close_loop` of `src/capabilities/core/life.rs`.

`close_loop_spec`: walking the slots of table `pid` from slot 1, the loop
empties every slot, each occupied one through a `Step.delete`
(`step_delete`), keeps the tables `Good` and the table live, and leaves
every other part of `Held` as it was. The chain of steps is `Steps`; the
state it ends in agrees with the tables and clock the loop leaves
(`Reached`), and a running thread still acts on the table there, as the
next Delete needs. Premise: the clock has room for one tick per slot
(at most 4096), so no Delete is refused and the hand-written fallback
never runs (`delete_succeeds`).
-/

import NonosExtraction.CapCoreCloseRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false
set_option linter.unusedSimpArgs false
namespace NonosExtraction.CapCoreView

/-- Zero or more specification steps. -/
inductive Steps (P : Formal.Cap.Plat) : Formal.Cap.St → Formal.Cap.St → Prop
  | refl (s : Formal.Cap.St) : Steps P s s
  | tail {a b c : Formal.Cap.St} : Steps P a b → Formal.Cap.Step P b c → Steps P a c

/-- `s` is `s0` but for its tables, clock and IPC state. -/
def SameBut (s0 s : Formal.Cap.St) : Prop :=
  s = { s0 with procs := s.procs, clock := s.clock, ipc := s.ipc }

/-- A close has reached tables `t` and clock `clock`: a chain of steps from
    `s0` ends in a state that agrees with them, and in which a running thread
    still acts on table `pid`. -/
def Reached (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (s0 : Formal.Cap.St)
    (t : Tables) (clock : Std.U64) (pid : Nat) : Prop :=
  ∃ s, Steps P s0 s ∧ abs kd s t clock = s ∧ Formal.Cap.Acts s pid ∧
    s.ipc = Formal.Cap.cancelGone s s0.ipc ∧
    SameBut s0 s

theorem abs_cancelled_self (kd : Std.U8 → Formal.Cap.Kind) (x : Formal.Cap.St) (b : Formal.Cap.St)
    (t : Tables) (c : Std.U64) :
    abs kd (Formal.Cap.cancelled x (abs kd b t c)) t c = Formal.Cap.cancelled x (abs kd b t c) := rfl

theorem lookup_abs_mono (kd : Std.U8 → Formal.Cap.Kind) (b b' : Formal.Cap.St) (t t' : Tables)
    (c c' : Std.U64) (h : ∀ y, (cell t' y).isSome = true → (cell t y).isSome = true)
    (x : Formal.Cap.Slot) (hx : ((abs kd b' t' c').lookup x).isSome = true) :
    ((abs kd b t c).lookup x).isSome = true := by
  rw [lookup_abs] at hx ⊢
  unfold cellN at hx ⊢
  split at hx
  · rename_i hp; rw [dif_pos hp]
    split at hx
    · rename_i hh; rw [dif_pos hh]
      simp only [Option.isSome_map] at hx ⊢
      exact h _ hx
    · simp at hx
  · simp at hx

theorem acts_cancelled (kd : Std.U8 → Formal.Cap.Kind) (b : Formal.Cap.St) (t t' : Tables)
    (c c' : Std.U64) (p : Nat) (ha : Formal.Cap.Acts (abs kd b t c) p) (hl : liveN t' p = true) :
    Formal.Cap.Acts (Formal.Cap.cancelled (abs kd b t c) (abs kd b t' c')) p := by
  obtain ⟨_, u, hu, hs⟩ := ha
  refine ⟨?_, u, ?_, hs⟩
  · show (abs kd b t' c').maskOf p ≠ none
    rw [maskOf_abs kd b t' c' p hl]; simp
  · show (Formal.Cap.cancelGone _ (abs kd b t c).ipc).th u = _
    unfold Formal.Cap.cancelGone; dsimp only; rw [hu]; rfl

theorem liveB_of_okB {t : Tables} {p h : Std.U32} (e : okB t p h = true) : liveB t p = true := by
  unfold okB at e; unfold liveB
  split at e
  · simp only [Bool.and_eq_true] at e; exact e.1.1
  · cases e

/-- `h` with new tables and clock. -/
def tcHeld (h : Held) (t : alloc.vec.Vec capabilities.core.types.Table) (c : Std.U64) : Held :=
  { h with tables := t, clock := c }

/-- `h1` is `h` but for its tables and clock. -/
def Rest (h h1 : Held) : Prop := h1 = tcHeld h h1.tables h1.clock

/-- **`close` Delete loop**: from slot 1 it empties every slot of table `pid`
    through `Step.delete`s, keeps the tables `Good`, every table liveness
    and mask (`SameRows`) and the table live, and changes nothing else in
    `Held`. -/
theorem close_loop_spec (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (s0 : Formal.Cap.St)
    (h : Held) (pid : Std.U32) (i : Std.Usize) (hi : i.val = pid.val)
    (h64 : System.Platform.numBits = 64) :
    ∀ (h1 : Held) (slot : Std.Usize),
      Rest h h1 → SameRows h.tables h1.tables → Good P kd h1.tables → liveB h1.tables pid = true →
      1 ≤ slot.val → slot.val ≤ 4096 →
      (∀ hd : Std.U32, hd.val < slot.val → cell h1.tables ⟨pid, hd⟩ = none) →
      h1.clock.val + (4096 - slot.val) ≤ U64.max →
      Reached P kd s0 h1.tables h1.clock pid.val →
    capabilities.core.life.close_loop h1 pid i slot ⦃ R =>
      R.2.1 = h.owners ∧ R.2.2.1 = h.members ∧ R.2.2.2.1 = h.objects ∧ R.2.2.2.2.1 = h.quota ∧
      R.2.2.2.2.2.1 = h.waits ∧ R.2.2.2.2.2.2.1 = h.ipc ∧ R.2.2.2.2.2.2.2.1 = h.notes ∧
      Good P kd R.1 ∧ SameRows h.tables R.1 ∧ liveB R.1 pid = true ∧ (∀ hd, cell R.1 ⟨pid, hd⟩ = none) ∧
      Reached P kd s0 R.1 R.2.2.2.2.2.2.2.2 pid.val ⦄ := by
  intro h1 slot e1 sr G hl hs1 hs2 hem hclk hr
  unfold capabilities.core.life.close_loop
  apply loop.spec_decr_nat
    (measure := fun (st : Held × Std.Usize) => 4097 - st.2.val)
    (inv := fun (st : Held × Std.Usize) =>
      Rest h st.1 ∧ SameRows h.tables st.1.tables ∧ Good P kd st.1.tables ∧ liveB st.1.tables pid = true ∧
      1 ≤ st.2.val ∧ st.2.val ≤ 4096 ∧
      (∀ hd : Std.U32, hd.val < st.2.val → cell st.1.tables ⟨pid, hd⟩ = none) ∧
      st.1.clock.val + (4096 - st.2.val) ≤ U64.max ∧
      Reached P kd s0 st.1.tables st.1.clock pid.val)
  · rintro ⟨h2, sl⟩ ⟨e2, sr2, G2, hl2, hs3, hs4, hem2, hclk2, hr2⟩
    unfold capabilities.core.life.close_loop.body
    simp only at e2 sr2 G2 hl2 hs3 hs4 hem2 hclk2 hr2
    step*
    · have := lt_of_liveB hl2; rw [hi]; exact this
    · rename_i hlt
      have hil : i.val < h2.tables.val.length := by have := lt_of_liveB hl2; rw [hi]; exact this
      have hrow : t.slots.val.length ≤ 4096 := G2.rows t (by rw [t_post]; exact List.getElem_mem hil)
      have hsl : sl.val < 4096 := by scalar_tac
      have hsln : sl.val < t.slots.val.length := by scalar_tac
      have hcast : (UScalar.cast .U32 sl).val = sl.val := by
        rw [UScalar.cast_val_eq]; exact Nat.mod_eq_of_lt (by simp [UScalarTy.numBits]; omega)
      have hcell : cell h2.tables ⟨pid, UScalar.cast .U32 sl⟩ = o := by
        have hT : h2.tables.val[pid.val]? = some t := by
          rw [← hi, List.getElem?_eq_getElem hil, t_post]
        have hlv : t.live = true := by
          have := hl2; unfold liveB at this; rw [hT] at this; exact this
        unfold cell; rw [hT]; simp only
        rw [if_pos ⟨hlv, by rw [hcast]; omega⟩, hcast, List.getElem?_eq_getElem hsln, o_post]
        rfl
      obtain ⟨s, hsteps, habs, hacts, hipc, hrest⟩ := hr2
      cases o with
      | none =>
        simp only [bind_tc_ok]
        step*
        refine ⟨?_, sr2, G2, hl2, by scalar_tac, by scalar_tac, ?_, by scalar_tac, ⟨s, hsteps, habs, hacts, hipc, hrest⟩,
          by scalar_tac⟩
        · unfold Rest at e2 ⊢; exact e2
        · intro hd hlt'
          by_cases he : hd.val = sl.val
          · have : hd = UScalar.cast .U32 sl := UScalar.eq_of_val_eq (by rw [hcast, he])
            rw [this]; exact hcell
          · exact hem2 hd (by scalar_tac)
      | some k =>
        simp only [lift, bind_tc_ok, alloc.vec.Vec.deref_mut]
        obtain ⟨⟨r, s1, i4⟩, hres, ⟨⟨hokr, v_post2, v_post3, v_post4, v_post5⟩, ⟨v_post6, _⟩, v_post8⟩⟩ :=
          WP.spec_imp_exists (step_delete P kd s ⟨h2.tables.val, h2.tables.property⟩ h2.clock pid
            (UScalar.cast .U32 sl) k G2 h64 hl2 hcell (by scalar_tac)
            (by have := hacts; rw [← habs] at this; exact this))
        simp only at hokr v_post2 v_post3 v_post4 v_post5 v_post6 v_post8
        subst hokr
        have hres' : capabilities.core.step.step h2.tables h2.clock pid
            (capabilities.core.types.Call.Delete (UScalar.cast UScalarTy.U32 sl)) =
            ok (core.result.Result.Ok (), s1, i4) := hres
        simp [hres, core.result.Result.is_err]
        simp [hres', core.result.Result.is_err]
        step*
        have hst := (v_post6 rfl).step
        have hl3 : liveB s1 pid = true := by
          have ho := okB_of_cell (t := h2.tables) (x := ⟨pid, UScalar.cast .U32 sl⟩) (by rw [hcell]; simp)
          have ho' : okB s1 pid (UScalar.cast .U32 sl) = true := by rw [v_post5]; exact ho
          exact liveB_of_okB ho'
        refine ⟨?_, rows_trans sr2 v_post4, v_post8, hl3, by scalar_tac, by scalar_tac, ?_, by scalar_tac, ?_,
          by scalar_tac⟩
        · unfold Rest at e2 ⊢; rw [e2]; rfl
        · intro hd hlt'
          show cell s1 _ = none
          rw [v_post3]
          split
          · rfl
          · rename_i hne
            have : hd.val < sl.val := by
              by_contra hc
              apply hne; congr 1; exact UScalar.eq_of_val_eq (by rw [hcast]; scalar_tac)
            have h0 : cell h2.tables ⟨pid, hd⟩ = none := hem2 hd this
            show Option.map _ (cell h2.tables ⟨pid, hd⟩) = none
            rw [h0]; rfl
        · have e0 : abs kd (abs kd s h2.tables h2.clock) h2.tables h2.clock = s := habs
          have hst' : Formal.Cap.Step P (abs kd (abs kd s h2.tables h2.clock) h2.tables h2.clock)
              (Formal.Cap.cancelled (abs kd (abs kd s h2.tables h2.clock) h2.tables h2.clock)
                (abs kd (abs kd s h2.tables h2.clock) s1 i4)) := hst
          rw [e0] at hst'
          refine ⟨_, Steps.tail hsteps hst', abs_cancelled_self kd _ _ _ _, ?_, ?_, ?_⟩
          · have ha := acts_cancelled kd (abs kd s h2.tables h2.clock) h2.tables s1 h2.clock i4 pid.val
              (by rw [e0]; exact hacts) (liveN_of_liveB hl3)
            rw [e0] at ha; exact ha
          · have hcells : ∀ y, (cell s1 y).isSome = true → (cell h2.tables y).isSome = true := by
              intro y hy; rw [v_post3] at hy; split at hy
              · simp at hy
              · simpa [Option.isSome_map] using hy
            show Formal.Cap.cancelGone _ s.ipc = _
            rw [hipc, Formal.Cap.cancelGone_twice]
            · exact Formal.Cap.cancelGone_congr _ (fun x => rfl)
            · intro x hx
              rw [← habs]
              exact lookup_abs_mono kd s (abs kd s h2.tables h2.clock) h2.tables s1 h2.clock i4 hcells x hx
          · unfold SameBut at hrest ⊢
            conv_lhs => rw [hrest]
            rfl
    · rename_i hge
      have hil : i.val < h2.tables.val.length := by have := lt_of_liveB hl2; rw [hi]; exact this
      have hT : h2.tables.val[pid.val]? = some t := by
        rw [← hi, List.getElem?_eq_getElem hil, t_post]
      have hge' : t.slots.val.length ≤ sl.val := by scalar_tac
      unfold Rest at e2
      refine ⟨congrArg (·.owners) e2, congrArg (·.members) e2, congrArg (·.objects) e2,
        congrArg (·.quota) e2, congrArg (·.waits) e2, congrArg (·.ipc) e2, congrArg (·.notes) e2,
        G2, sr2, hl2, fun hd => ?_, hr2⟩
      by_cases hlt : hd.val < sl.val
      · exact hem2 hd hlt
      · unfold cell; rw [hT]; dsimp only
        split
        · rw [List.getElem?_eq_none (by omega)]; rfl
        · rfl
  · exact ⟨e1, sr, G, hl, hs1, hs2, hem, hclk, hr⟩

#print axioms close_loop_spec

end NonosExtraction.CapCoreView

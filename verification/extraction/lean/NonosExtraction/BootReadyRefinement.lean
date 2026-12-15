/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The state the kernel boots into, `Held::new` and then the `open` of init, is
`Ready`: `run_refines` and `runs_reachable` apply from the first call on.
-/
import NonosExtraction.BootOpenRefinement
import NonosExtraction.ReachShapeRefinement
open Aeneas Aeneas.Std Result
open nonos_m_capabilities_core_step
namespace NonosExtraction.SpaceMember
open NonosExtraction.CapCoreView

theorem table_new_fresh (mask : Std.U64) (capacity : Std.Usize) :
    capabilities.core.types.Table.new mask capacity ⦃ T =>
      (∀ x ∈ T.slots.val, x = none) ∧
      (∀ l ∈ T.links.val, l = capabilities.core.links.Link.NONE) ∧
      T.slots.length = T.links.length ∧ T.slots.length ≤ 4096 ⦄ := by
  unfold capabilities.core.types.Table.new
  have hS : capabilities.core.types.SLOTS.val = 4096 := by
    unfold capabilities.core.types.SLOTS; rfl
  split
  · step* <;> try rfl
    refine ⟨fun x hx => ?_, fun l hl => ?_, by rw [v_post2, v1_post2], by rw [v_post2, hS]⟩
    · rw [v_post1] at hx; exact List.eq_of_mem_replicate hx
    · rw [v1_post1] at hl; exact List.eq_of_mem_replicate hl
  · rename_i hc
    step* <;> try rfl
    refine ⟨fun x hx => ?_, fun l hl => ?_, by rw [v_post2, v1_post2], ?_⟩
    · rw [v_post1] at hx; exact List.eq_of_mem_replicate hx
    · rw [v1_post1] at hl; exact List.eq_of_mem_replicate hl
    · rw [v_post2]; have : ¬ capacity.val > 4096 := by rw [← hS]; exact hc
      omega

theorem boot_ready (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (e n key : Std.Usize)
    (mask : Std.U64) (capacity : Std.Usize) (h0 h1 : Held) (h64 : System.Platform.numBits = 64)
    (hn : capabilities.core.life.Held.new e n = ok h0)
    (ho : capabilities.core.life.open h0 1#u32 key mask capacity = ok h1) :
    Ready P kd (Formal.Cap.init P) (tabs h1) h1.ipc := by
  obtain ⟨h, eh, R, -⟩ := WP.spec_imp_exists (new_start P kd e n h64)
  obtain ⟨h', eh', -, ht, hth, -⟩ := WP.spec_imp_exists (new_shape e n h64)
  rw [hn] at eh eh'; injection eh with eh; injection eh' with eh'; subst eh eh'
  obtain ⟨⟨T, eT, hT⟩, ⟨r, er, hi⟩, -⟩ := open_effect h0 h1 1#u32 key mask capacity ho
  obtain ⟨Ts, Tl, Tlen, Trow⟩ := spec_of (table_new_fresh mask capacity) eT
  have ht1 : ∀ j, (tabs h1).val[j]? = if j = 1 then some T else if j = 0 then
      some capabilities.core.types.Table.EMPTY else none := by
    intro j; show h1.tables.val[j]? = _
    have ht0 : h0.tables.val = [] := ht
    rw [hT j]; unfold grown; simp only [ht0, List.length_nil]
    split_ifs <;> try simp_all
    omega
  have hlen : (tabs h1).val.length = 2 := by
    have a := ht1 1; have b := ht1 2; simp only [reduceIte] at a b
    have := (List.getElem?_eq_some_iff.mp a).1; have := List.getElem?_eq_none_iff.mp b; omega
  have hmem : ∀ U ∈ (tabs h1).val, U = T ∨ U = capabilities.core.types.Table.EMPTY := by
    intro U hU
    obtain ⟨j, hj, hjU⟩ := List.getElem_of_mem hU
    have := ht1 j; rw [List.getElem?_eq_getElem hj, hjU] at this
    split_ifs at this <;> simp_all
  have hE : capabilities.core.types.Table.EMPTY.slots.val = [] ∧
      capabilities.core.types.Table.EMPTY.links.val = [] := by
    unfold capabilities.core.types.Table.EMPTY; exact ⟨rfl, rfl⟩
  have F : Fresh (tabs h1) := {
    empty := by
      intro U hU i
      rcases hmem U hU with rfl | rfl
      · cases e : U.slots.val[i]? with
        | none => rfl
        | some x => rw [Ts x (List.mem_of_getElem? e)]; rfl
      · rw [hE.1]; rfl
    links := by
      intro U hU l hl
      rcases hmem U hU with rfl | rfl
      · exact Tl l hl
      · rw [hE.2] at hl; cases hl
    len := by
      intro U hU
      rcases hmem U hU with rfl | rfl
      · exact Tlen.le
      · change capabilities.core.types.Table.EMPTY.slots.val.length ≤ _
        rw [hE.1]; exact Nat.zero_le _
    rows := by
      intro U hU
      rcases hmem U hU with rfl | rfl
      · exact Trow
      · change capabilities.core.types.Table.EMPTY.slots.val.length ≤ 4096
        rw [hE.1]; decide
    tables := by show (tabs h1).val.length ≤ _; rw [hlen]; decide }
  obtain ⟨Sr, hrl⟩ := reset_shape_any h0.ipc r 1#u32 R.shape er
  obtain ⟨-, hth', -⟩ := reset_ok h0.ipc 1#u32 R.shape r er
  have h0th : h0.ipc.th.val = [] := hth
  have hthl : h1.ipc.th.val.length = 2 := by
    rw [hi]; show r.th.val.length = 2; rw [hrl, h0th]; rfl
  have hrun : ∀ (q : Nat) x, h1.ipc.th.val[q]? = some x → x = capabilities.core.ipc.types.TState.Running := by
    intro q x hx
    rw [hi] at hx; change r.th.val[q]? = some x at hx
    rw [hth' q, h0th] at hx
    unfold grown at hx
    split_ifs at hx <;> simp_all
  have hno : 2 ≤ capabilities.core.ipc.types.NO_TABLE.val := by
    unfold capabilities.core.ipc.types.NO_TABLE; decide
  refine {
    good := fresh_good P kd F
    shape := by rw [hi]; exact space_set_shape r Sr _ _
    len := by rw [hthl]; decide
    past := fun q _ => rfl
    rest := fun q hq => ⟨?_, rfl, rfl⟩
    room := by show (tabs h1).val.length ≤ _; rw [hlen]; exact hno
    blk := fun q x y hx _ hs => ?_ }
  · have hq2 : 2 ≤ q := by
      have : h1.ipc.th.length = h1.ipc.th.val.length := rfl
      omega
    have hl : Slice.length (tabs h1) = 2 := hlen
    show q = spaceAbs (Slice.length (tabs h1)) q capabilities.core.ipc.types.NO_TABLE
    rw [hl]; unfold spaceAbs; rw [if_pos ⟨hno, rfl⟩]
  · rw [hrun q x hx] at hs; exact absurd rfl hs

#print axioms NonosExtraction.SpaceMember.boot_ready
end NonosExtraction.SpaceMember

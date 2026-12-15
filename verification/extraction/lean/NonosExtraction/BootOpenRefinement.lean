/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**The kernel boots into the boot state of the specification** (F-6).
`boot_abs`: `Held::new` and then the `open` of init, table 1 under the
ceiling, leave a state whose abstraction is `Formal.Cap.init`, the state
`Formal.Cap.Reachable` starts from (`boot_reachable`).
-/
import NonosExtraction.OpenEffectRefinement
import NonosExtraction.StartReadyRefinement
open Aeneas Aeneas.Std Result
open nonos_m_capabilities_core_step
namespace NonosExtraction.SpaceMember
open NonosExtraction.CapCoreView

theorem boot_abs (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (e n key : Std.Usize)
    (mask : Std.U64) (capacity : Std.Usize) (h0 h1 : Held) (h64 : System.Platform.numBits = 64)
    (hn : capabilities.core.life.Held.new e n = ok h0)
    (ho : capabilities.core.life.open h0 1#u32 key mask capacity = ok h1)
    (hm : mask.val = P.ceiling) :
    absI kd (Formal.Cap.init P) (tabs h1) h1.ipc h1.clock = Formal.Cap.init P := by
  obtain ⟨h, eh, R, -⟩ := WP.spec_imp_exists (new_start P kd e n h64)
  obtain ⟨h', eh', hck, ht, hth, hsp, hnx, hib, hrt, -⟩ := WP.spec_imp_exists (new_shape e n h64)
  rw [hn] at eh eh'; injection eh with eh; injection eh' with eh'; subst eh eh'
  obtain ⟨⟨T, eT, hT⟩, ⟨r, er, hi⟩, hc⟩ := open_effect h0 h1 1#u32 key mask capacity ho
  have h1u : (UScalar.cast .Usize 1#u32).val = 1 := cast_u32_usize _
  have ht1 : ∀ j, (tabs h1).val[j]? = if j = 1 then some T else if j = 0 then
      some capabilities.core.types.Table.EMPTY else none := by
    intro j; show h1.tables.val[j]? = _
    have ht0 : h0.tables.val = [] := ht
    rw [hT j]; unfold grown; simp only [ht0, List.length_nil]
    split_ifs <;> (try simp_all) <;> omega
  have hlen : (tabs h1).val.length = 2 := by
    have a := ht1 1; have b := ht1 2; simp only [reduceIte] at a b
    have := (List.getElem?_eq_some_iff.mp a).1; have := List.getElem?_eq_none_iff.mp b; omega
  obtain ⟨-, hth', hsp', hin', hre'⟩ := reset_ok h0.ipc 1#u32 R.shape r er
  unfold absI CapCoreView.abs Formal.Cap.init
  obtain ⟨Tl, Tm, Ts⟩ := spec_of (table_new_spec mask capacity) eT
  congr 1
  case e_procs =>
    funext p
    by_cases p1 : p = 1
    · subst p1
      have hl : liveN (tabs h1) 1 = true := by
        unfold liveN; rw [if_pos (by norm_num), ht1 1, if_pos rfl]; exact Tl
      rw [if_pos hl, if_pos rfl]
      congr 1; congr 1
      · unfold maskN; rw [ht1 1, if_pos rfl]; show T.mask.val = _; rw [Tm, hm]
      · funext k
        have hk : cellN (tabs h1) 1 k = none := by
          unfold cellN; split
          · rename_i hp; split
            · rename_i hh; unfold cell; rw [refOf_pid, ht1 1, if_pos rfl]
              dsimp only
              split
              · cases e : T.slots.val[(refOf 1 k hp hh).handle.val]? with
                | none => rfl
                | some x => rw [Ts x (List.mem_of_getElem? e)]; rfl
              · rfl
            · rfl
          · rfl
        rw [hk]; rfl
    · rw [if_neg p1]
      have hl : liveN (tabs h1) p = false := by
        unfold liveN; split
        · rw [ht1 p, if_neg p1]
          by_cases p0 : p = 0
          · rw [if_pos p0]; show capabilities.core.types.Table.EMPTY.live = false
            unfold capabilities.core.types.Table.EMPTY; rfl
          · rw [if_neg p0]
        · rfl
      rw [hl]; rfl
  case e_clock => rw [hc, hck]; rfl
  case e_ipc =>
    have h0th : h0.ipc.th.val = [] := hth
    have g : ∀ {α : Type} (x : α) (q : Nat), grown ([] : List α) ((1#u32 : Std.U32).val + 1) x q =
        if q < 2 then some x else none := fun x q => by unfold grown; simp
    have hs : ∀ q, h1.ipc.space.val[q]? = if q = 1 then some 1#u32 else
        if q < 2 then some capabilities.core.ipc.types.NO_TABLE else none := by
      intro q; rw [hi]; simp only [alloc.vec.Vec.set, h1u]
      have hl : 1 < r.space.val.length := by
        have := hsp' 1; rw [hsp, g, if_pos (by omega)] at this
        exact (List.getElem?_eq_some_iff.mp this).1
      rw [getElem?_set_nat _ _ _ _ hl, hsp' q, hsp, g]
    show ipcAbs Formal.Cap.Ipc.empty h1.ipc (tabs h1).length = Formal.Cap.Ipc.empty
    unfold ipcAbs Formal.Cap.Ipc.empty
    have hlen' : Slice.length (tabs h1) = 2 := hlen
    have hno : 2 ≤ capabilities.core.ipc.types.NO_TABLE.val := by
      unfold capabilities.core.ipc.types.NO_TABLE; decide
    congr 1 <;> funext q
    · rw [hi]; dsimp only; rw [hth' q, h0th, g]
      split_ifs <;> rfl
    · rw [hi]; dsimp only; rw [hin', hib, g]
      split_ifs <;> rfl
    · rw [hi]; dsimp only; rw [hre', hrt, g]
      split_ifs <;> rfl
    · rw [hs q, hlen']
      by_cases q1 : q = 1
      · subst q1; rw [if_pos rfl]; show spaceAbs 2 1 1#u32 = 1
        rw [spaceAbs_of_lt (by decide)]; rfl
      · rw [if_neg q1]
        by_cases q2 : q < 2
        · rw [if_pos q2]; show spaceAbs 2 q capabilities.core.ipc.types.NO_TABLE = q
          unfold spaceAbs; rw [if_pos ⟨hno, rfl⟩]
        · rw [if_neg q2]

/-- **`boot_reachable`.** The state after `Held::new` and the `open` of init
abstracts to a reachable state of the specification. -/
theorem boot_reachable (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (e n key : Std.Usize) (mask : Std.U64) (capacity : Std.Usize) (h0 h1 : Held)
    (h64 : System.Platform.numBits = 64)
    (hn : capabilities.core.life.Held.new e n = ok h0)
    (ho : capabilities.core.life.open h0 1#u32 key mask capacity = ok h1)
    (hm : mask.val = P.ceiling) :
    Formal.Cap.Reachable P (absI kd (Formal.Cap.init P) (tabs h1) h1.ipc h1.clock) := by
  rw [boot_abs P kd e n key mask capacity h0 h1 h64 hn ho hm]
  exact .boot

#print axioms NonosExtraction.SpaceMember.boot_abs
#print axioms NonosExtraction.SpaceMember.boot_reachable

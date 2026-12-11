/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**An open keeps every space listed.** `open_member`: after `life::open`
(src/capabilities/core/life.rs), as Aeneas extracted it, `SpaceListed`
still holds when no thread but the process itself is listed in the group
of the opened pid, the state `close` leaves behind it (`close_space`
empties the list), and the member and table vectors have one length, as
`open` grows them together. The process names its own table and its list is the
process alone; every other slot is as before or `NO_TABLE`
(`reset_space`) and names a list the open keeps (`getElem?_resize`).
With `join_member` and `leave_member`, every writer of member lists and
space slots keeps the invariant.
-/
import NonosExtraction.SpaceLeaveRefinement
open Aeneas Aeneas.Std Result
open nonos_m_capabilities_core_step
namespace NonosExtraction.SpaceMember
open NonosExtraction.CapCoreView

theorem open_member (h h' : Held) (pid : Std.U32) (key : Std.Usize) (mask : Std.U64)
    (capacity : Std.Usize) (hm : SpaceListed h)
    (hML : h.members.val.length = h.tables.val.length)
    (hfree : ∀ t, Listed h pid.val t → t = pid.val)
    (hstep : capabilities.core.life.open h pid key mask capacity = ok h') : SpaceListed h' := by
  unfold capabilities.core.life.open at hstep
  simp only [lift, bind_tc_ok] at hstep
  have hci : (UScalar.cast .Usize pid).val = pid.val := cast_u32_usize pid
  obtain ⟨⟨v, v1, v2⟩, ev, hstep⟩ := bind_ok_inv hstep
  /- The member lists after the resize keep every list there was. -/
  have hv2 : ∀ (g : Nat) m, h.members.val[g]? = some m → v2.val[g]? = some m := by
    intro g m hg
    split at ev
    · rename_i hle
      obtain ⟨n, en, ev⟩ := bind_ok_inv ev
      obtain ⟨_, -, ev⟩ := bind_ok_inv ev
      obtain ⟨_, -, ev⟩ := bind_ok_inv ev
      obtain ⟨v5, e5, ev⟩ := bind_ok_inv ev
      simp only [Result.ok.injEq, Prod.mk.injEq] at ev; obtain ⟨-, -, rfl⟩ := ev
      unfold alloc.vec.Vec.resize at e5
      have hgl := (List.getElem?_eq_some_iff.mp hg).1
      split at e5
      · rename_i hlt; exfalso
        have := UScalar.add_equiv (UScalar.cast .Usize pid) 1#usize
        rw [en] at this
        have hle' : h.tables.val.length ≤ (UScalar.cast .Usize pid).val := hle
        simp only [alloc.vec.Vec.length] at hlt
        omega
      · injection e5 with e5; subst e5
        have := UScalar.add_equiv (UScalar.cast .Usize pid) 1#usize
        rw [en] at this
        have hle' : h.tables.val.length ≤ (UScalar.cast .Usize pid).val := hle
        rw [getElem?_resize _ _ _ _ (by omega)]
        simp only [hgl, if_true, hg]
    · simp only [Result.ok.injEq, Prod.mk.injEq] at ev; obtain ⟨-, -, rfl⟩ := ev; exact hg
  obtain ⟨t0, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨⟨_, b1⟩, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨⟨_, b2⟩, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨⟨_, b3⟩, e3, hstep⟩ := bind_ok_inv hstep
  obtain ⟨i2, er, hstep⟩ := bind_ok_inv hstep
  obtain ⟨⟨_, b4⟩, e4, hstep⟩ := bind_ok_inv hstep
  obtain ⟨w, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨q, -, hstep⟩ := bind_ok_inv hstep
  simp only [alloc.vec.Vec.index_mut_slice_index] at e3 e4
  obtain ⟨hml, rfl⟩ := imu_ok_inv e3
  obtain ⟨hsl, rfl⟩ := imu_ok_inv e4
  injection hstep with hstep; subst hstep
  have hsl' : pid.val < i2.space.val.length := by rw [← hci]; exact hsl
  have hml' : pid.val < v2.val.length := by rw [← hci]; exact hml
  intro t x hx hn
  simp only [alloc.vec.Vec.set, hci] at hx
  rw [getElem?_set_nat _ _ _ _ hsl'] at hx
  unfold Listed
  simp only [alloc.vec.Vec.set, hci]
  by_cases ht : t = pid.val
  · rw [if_pos ht] at hx; cases hx
    rw [getElem?_set_nat _ _ _ _ hml', if_pos rfl]
    exact ⟨_, rfl, pid, by simp [alloc.slice.Slice.into_vec, Array.to_slice, Array.make], ht.symm⟩
  rw [if_neg ht] at hx
  rcases reset_space _ _ _ er t x hx with h0 | h1
  · exact absurd h0 hn
  obtain ⟨m, hmx, y, hy, hyt⟩ := hm t x h1 hn
  have hxp : x.val ≠ pid.val := fun e => ht (hfree t (e ▸ ⟨m, hmx, y, hy, hyt⟩))
  rw [getElem?_set_nat _ _ _ _ hml', if_neg hxp]
  exact ⟨m, hv2 _ _ hmx, y, hy, hyt⟩

end NonosExtraction.SpaceMember

#print axioms NonosExtraction.SpaceMember.open_member

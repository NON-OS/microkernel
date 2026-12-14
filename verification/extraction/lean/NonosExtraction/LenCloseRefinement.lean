/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**A close keeps one member list and one owner per table.** `close_len`: after
`life::close` (src/capabilities/core/life.rs), as Aeneas extracted it,
`SameLen` still holds. Its Delete loop keeps the liveness and mask of
every table (`close_loop_spec`), so the number of tables, and the close
then writes one table, one owner and one member list in place. The premises are the
ones `close_post` takes for that loop: `Good` tables, a clock with room
for every Delete, `Formal.Cap.IpcInv` of the start and `pid` acting.
-/
import NonosExtraction.LenRunRefinement
import NonosExtraction.CapCoreCloseRefinesRefinement
import NonosExtraction.CapCoreMaskSpecRefinement
open Aeneas Aeneas.Std Result
open nonos_m_capabilities_core_step
namespace NonosExtraction.SpaceMember
open NonosExtraction.CapCoreView

theorem close_len (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St)
    (h h' : Held) (pid : Std.U32) (key : Std.Usize)
    (G : Good P kd h.tables) (h64 : System.Platform.numBits = 64)
    (hclk : h.clock.val + 4096 ≤ U64.max)
    (J : Formal.Cap.IpcInv P (absI kd base h.tables h.ipc h.clock))
    (hacts : Formal.Cap.Acts (absI kd base h.tables h.ipc h.clock) pid.val)
    (hl : SameLen h) (hstep : capabilities.core.life.close h pid key = ok h') : SameLen h' := by
  unfold capabilities.core.life.close at hstep
  simp only [lift, bind_tc_ok] at hstep
  obtain ⟨b, eo, hstep⟩ := bind_ok_inv hstep
  cases b
  · simp at hstep; rw [← hstep]; exact hl
  simp only [if_true] at hstep
  have hlv := owned_live h pid key eo
  have hem : ∀ hd : Std.U32, hd.val < (1#usize : Std.Usize).val → cell h.tables ⟨pid, hd⟩ = none := by
    intro hd hlt
    have h0 : hd.val = 0 := by simp at hlt; omega
    unfold cell; split
    · rw [if_neg (fun hc => hc.2 h0)]
    · rfl
  have hreach : Reached P kd (absI kd base h.tables h.ipc h.clock) h.tables h.clock pid.val :=
    ⟨_, DelChain.refl _, rfl, hacts, (cancelGone_self J).symm, rfl⟩
  obtain ⟨R, eR, o1, o2, o3, o4, o5, o6, o7, G', sr, hl', hcells, hr⟩ := WP.spec_imp_exists
    (close_loop_spec P kd (absI kd base h.tables h.ipc h.clock) h pid (UScalar.cast .Usize pid)
      (cast_u32_usize pid) h64 h 1#usize rfl (rows_refl _) G hlv (by simp) (by simp) hem
      (by simp; omega) hreach)
  rw [eR] at hstep
  obtain ⟨v, v1, v2, o, q, w, i1, n, i2⟩ := R
  simp only [bind_tc_ok] at hstep
  simp only at o1 o2 sr
  subst o1 o2
  have hvl : v.val.length = h.tables.val.length := NonosExtraction.CapCoreMask.rows_length sr
  obtain ⟨_, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨_, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨⟨_, rb⟩, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨_, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨_, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨⟨_, sb⟩, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨_, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨⟨_, tb⟩, et, hstep⟩ := bind_ok_inv hstep
  obtain ⟨⟨_, ob⟩, eob, hstep⟩ := bind_ok_inv hstep
  obtain ⟨⟨_, mb⟩, emb, hstep⟩ := bind_ok_inv hstep
  obtain ⟨_, -, hstep⟩ := bind_ok_inv hstep
  simp only [alloc.vec.Vec.index_mut_slice_index] at et eob emb
  obtain ⟨-, rfl⟩ := imu_ok_inv et
  obtain ⟨-, rfl⟩ := imu_ok_inv eob
  obtain ⟨-, rfl⟩ := imu_ok_inv emb
  injection hstep with hh'
  subst hh'
  unfold SameLen at *
  simp only [alloc.vec.Vec.set, List.length_set]
  rw [hvl]; exact hl

end NonosExtraction.SpaceMember

#print axioms NonosExtraction.SpaceMember.close_len

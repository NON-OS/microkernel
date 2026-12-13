/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**`close` refines `exit`.** `close_post`: a close by the owner runs its
Delete loop as a chain of `Step.delete`s (`close_loop_spec`) from the state
it starts in, and what it then writes (the cancel of threads blocked through
the emptied slots, the release of the caller waiting on `pid` reply, the
reset of `pid` IPC state, `NO_TABLE` as its table and an empty table at
`pid`) is `Formal.Cap.exitPost` of the state the chain reached, read with
`closeBase`. `close_refines` (`CapCoreCloseExitRefinement.lean`) closes the
chain with `Step.exit`.

The premises, by name:
* `S`, `hL`, `hp`, `hn`, `hpast`: the IPC vectors' shape, `pid` inside
  them, fewer tables than `NO_TABLE`, and threads past the vectors running
  and owed nothing in the base, as in `leave_refines`.
* `hblk`: a blocked thread acts on a table index, never on `NO_TABLE`,
  which `leave` and `close` write only after resetting the thread.
* `G`, `hclk`: the tables are `Good`, and the clock has room for every
  Delete (so `close` spent-clock fallback is never taken,
  `delete_succeeds`).
* `J`: `Formal.Cap.IpcInv` of the start, which every step keeps
  (`ipcinv_reachable`); it puts the slot of every blocked thread in the tables
  and pairs each reply wait with its owed reply.
* `hacts`, `hown`, `hin`: `pid` acts on its table, no other thread does,
  and nothing waits in its inbox: the state in which the last thread of a
  process ends.
-/

import NonosExtraction.CapCoreClosePostRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

set_option maxHeartbeats 4000000 in
theorem close_post (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St)
    (h h' : Held) (pid : Std.U32) (key : Std.Usize) (S : IpcShape h.ipc)
    (hL : h.ipc.th.val.length ≤ 2 ^ 32) (hp : pid.val < h.ipc.th.val.length)
    (hn : h.tables.length ≤ capabilities.core.ipc.types.NO_TABLE.val)
    (hpast : ∀ q, h.ipc.th.length ≤ q → base.ipc.th q = .running ∧ base.ipc.replyTo q = none)
    (hblk : ∀ q x y, h.ipc.th.val[q]? = some x → h.ipc.space.val[q]? = some y →
      (tAbs x).slot ≠ none → spaceAbs h.tables.length q y = y.val)
    (G : Good P kd h.tables) (h64 : System.Platform.numBits = 64)
    (hclk : h.clock.val + 4096 ≤ U64.max)
    (J : Formal.Cap.IpcInv P (absI kd base h.tables h.ipc h.clock))
    (hacts : Formal.Cap.Acts (absI kd base h.tables h.ipc h.clock) pid.val)
    (hown : ∀ u, (absI kd base h.tables h.ipc h.clock).ipc.space u = pid.val → u = pid.val)
    (hin : (absI kd base h.tables h.ipc h.clock).ipc.inbox pid.val = none)
    (hstep : capabilities.core.life.close h pid key = ok h') :
    h' = h ∨ ∃ s, DelChain P pid.val (absI kd base h.tables h.ipc h.clock) s ∧ Formal.Cap.Acts s pid.val ∧
      (∀ hd, s.lookup ⟨pid.val, hd⟩ = none) ∧
      s.ipc = Formal.Cap.cancelGone s (absI kd base h.tables h.ipc h.clock).ipc ∧
      SameBut (absI kd base h.tables h.ipc h.clock) s ∧
      absI kd (closeBase base pid.val) h'.tables h'.ipc h'.clock = Formal.Cap.exitPost s pid.val := by
  unfold capabilities.core.life.close at hstep
  simp only [lift, bind_tc_ok] at hstep
  obtain ⟨b, eo, hstep⟩ := bind_ok_inv hstep
  cases b
  · simp at hstep; exact Or.inl hstep.symm
  simp only [if_true] at hstep
  have hlv := owned_live h pid key eo
  right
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
  simp only at o1 o2 o3 o4 o5 o6 o7 G' sr hl' hcells hr
  subst o6
  obtain ⟨⟨w0, i3⟩, ec, hstep⟩ := bind_ok_inv hstep
  have ec' : capabilities.core.ipc.cancel.cancel_gone v h.ipc = ok (w0, i3) := ec
  obtain ⟨cs, ci, cr, clen, cth⟩ := cancel_gone_ok v h.ipc w0 i3 hL ec'
  have hp3 : pid.val < i3.th.val.length := by rw [clen]; exact hp
  obtain ⟨i4, er, hstep⟩ := bind_ok_inv hstep
  rw [reach_noop i3 pid hp3] at er; injection er with er; subst er
  have hci : (UScalar.cast .Usize pid).val = pid.val := cast_u32_usize pid
  obtain ⟨⟨r0, rb⟩, eim, hstep⟩ := bind_ok_inv hstep
  simp only [alloc.vec.Vec.index_mut_slice_index] at eim
  obtain ⟨hrl, rbe⟩ := imu_ok_inv eim
  have r0e : r0 = i3.reply_to.val[(UScalar.cast .Usize pid).val] := by
    rw [imu_val _ _ hrl] at eim; injection eim with eim; injection eim with eim; exact eim.symm
  subst rbe
  obtain ⟨v3, ev3, hstep⟩ := bind_ok_inv hstep
  obtain ⟨i5, er5, hstep⟩ := bind_ok_inv hstep
  obtain ⟨⟨s5, sb⟩, esp, hstep⟩ := bind_ok_inv hstep
  simp only [alloc.vec.Vec.index_mut_slice_index] at esp
  obtain ⟨-, sbe⟩ := imu_ok_inv esp
  subst sbe
  obtain ⟨w1, ew, hstep⟩ := bind_ok_inv hstep
  obtain ⟨⟨t5, tb⟩, et, hstep⟩ := bind_ok_inv hstep
  simp only [alloc.vec.Vec.index_mut_slice_index] at et
  obtain ⟨htl, tbe⟩ := imu_ok_inv et
  subst tbe
  obtain ⟨⟨_, ob⟩, eow, hstep⟩ := bind_ok_inv hstep
  obtain ⟨⟨_, mb⟩, emb, hstep⟩ := bind_ok_inv hstep
  obtain ⟨q1, eq1, hstep⟩ := bind_ok_inv hstep
  injection hstep with hh'
  subst hh'
  -- The thread states after the reply release.
  have hv3 : (r0 = none → v3.val = i3.th.val) ∧
      (∀ c, r0 = some c → v3.val = i3.th.val.set c.val .Running) := by
    constructor
    · intro e; rw [e] at ev3; simp only at ev3; injection ev3 with ev3; rw [← ev3]
    · intro c e; rw [e] at ev3
      simp only [alloc.vec.Vec.index_mut_slice_index] at ev3
      obtain ⟨⟨_, f⟩, e1, e2⟩ := bind_ok_inv ev3
      obtain ⟨_, fe⟩ := imu_ok_inv e1
      subst fe; injection e2 with e2; rw [← e2]
      simp
  have hv3l : v3.val.length = i3.th.val.length := by
    cases e : r0 with
    | none => rw [hv3.1 e]
    | some c => rw [hv3.2 c e]; simp
  obtain ⟨q1', q2', q3', q4', -, -⟩ := reset_ok2 _ pid i5 (by show pid.val < v3.val.length; omega) er5
  simp only at q1' q2' q3' q4'
  obtain ⟨s, hsteps, habs, hacts', hipc', hsb⟩ := hr
  refine ⟨s, hsteps, hacts', ?_, hipc', hsb, ?_⟩
  · intro hd
    rw [← habs, lookup_abs]
    cases e : cellN v pid.val hd with
    | none => rfl
    | some k =>
      exfalso
      obtain ⟨r, hr1, hr2⟩ := exists_ref (t := v) (p := pid.val) (h := hd) (by rw [e]; simp)
      have hrp : r = ⟨pid, r.handle⟩ := by
        cases r with
        | mk rp rh =>
          simp only [absSlot, Formal.Cap.Slot.mk.injEq] at hr1
          congr 1; exact UScalar.eq_of_val_eq hr1.1
      rw [hrp, hcells, e] at hr2; cases hr2
  -- The table count is the one close started with.
  have hlen : v.val.length = h.tables.val.length := by
    have k : ∀ p : Nat, (v.val[p]?).isSome = (h.tables.val[p]?).isSome := by
      intro p; have := congrArg Option.isSome (sr p); simpa using this
    apply Nat.le_antisymm
    · by_contra hc
      have := k h.tables.val.length
      rw [List.getElem?_eq_getElem (by omega), List.getElem?_eq_none (by omega)] at this
      simp at this
    · by_contra hc
      have := k v.val.length
      rw [List.getElem?_eq_none (by omega), List.getElem?_eq_getElem (by omega)] at this
      simp at this
  -- The IPC of the specification state is the abstraction of what cancel_gone left.
  have hsI : s.ipc = ipcAbs base.ipc i3 h.tables.length := by
    rw [hipc', absI_ipc]
    rw [Formal.Cap.cancelGone_congr (s2 := abs kd base v i2) _ (fun x => by
      rw [← habs, lookup_abs, lookup_abs])]
    exact (cancel_gone_abs kd base v i2 base.ipc h.ipc i3 w0 h.tables.length S hL
      (fun q hq => (hpast q hq).1) hblk ec').symm
  have hsP : s.procs = (abs kd base v i2).procs := by rw [← habs]; rfl
  have hsC : s.clock = i2.val := by rw [← habs]; rfl
  unfold SameBut at hsb
  rw [hsb, hsP, hsC, hsI]
  unfold absI abs closeBase Formal.Cap.exitPost
  simp only
  have hpv : pid.val < v.val.length := lt_of_liveB hl'
  have hn' : Slice.length (v.set (UScalar.cast .Usize pid) capabilities.core.types.Table.EMPTY) =
      h.tables.length := by
    show (v.set _ _).val.length = h.tables.val.length
    rw [alloc.vec.Vec.set_val_eq, List.length_set, hlen]
  congr 1
  · have e := procs_set_empty kd base base v i2 i2 (UScalar.cast .Usize pid) (by rw [cast_u32_usize]; exact hpv)
    unfold abs at e; simp only at e; rw [cast_u32_usize] at e; exact e
  · rw [hn']
    obtain ⟨-, u, -, hsu⟩ := hacts
    have hu := hown u hsu
    subst hu
    rw [absI_ipc] at hsu hin
    unfold ipcAbs
    simp only
    -- Facts about the start state the four fields use.
    have hTH : ∀ q, (absI kd base h.tables h.ipc h.clock).ipc.th q =
        match h.ipc.th.val[q]? with | some x => tAbs x | none => base.ipc.th q := by
      intro q; rw [absI_ipc]; rfl
    have hRl : pid.val < h.ipc.reply_to.val.length := by
      have : h.ipc.th.val.length = h.ipc.reply_to.val.length := S.reply; omega
    have hR0e : h.ipc.reply_to.val[pid.val]? = some r0 := by
      have e := List.getElem?_eq_getElem hrl
      rw [← r0e, cr, hci] at e; exact e
    have hR0 : (absI kd base h.tables h.ipc h.clock).ipc.replyTo pid.val = r0.map (·.val) := by
      rw [absI_ipc]; unfold ipcAbs; simp only [hR0e]
    congr 1
    all_goals funext q
    · -- thread states
      rw [q2']
      by_cases hq : q = pid.val
      · subst hq
        rw [List.getElem?_set_self (by rw [hv3l, clen]; exact hp)]
        simp [tAbs]
      · rw [List.getElem?_set_ne (Ne.symm hq)]
        have hrw : ((match i3.th.val[q]? with | some x => tAbs x | none => base.ipc.th q) =
            .replyWait pid.val) ↔ (absI kd base h.tables h.ipc h.clock).ipc.th q = .replyWait pid.val := by
          rw [hTH q, cth q]
          cases h.ipc.th.val[q]? with
          | none => rfl
          | some x => exact cgTh_replyWait _ _ _ _ x
        by_cases hc : ∃ c : Std.U32, r0 = some c ∧ c.val = q
        · obtain ⟨c, hc0, hcq⟩ := hc
          subst hcq
          have hcl : c.val < i3.th.val.length := by
            rw [clen]; exact S.owed pid.val c (by rw [hR0e, hc0])
          rw [hv3.2 c hc0, List.getElem?_set_self hcl]
          have hw := J.replyBack pid.val c.val (by rw [hR0, hc0]; rfl)
          have hw' := hrw.2 hw
          rw [List.getElem?_eq_getElem hcl] at hw' ⊢
          simp only at hw' ⊢
          rw [if_pos (Or.inr hw')]
          rfl
        · have hv : v3.val[q]? = i3.th.val[q]? := by
            cases e : r0 with
            | none => rw [hv3.1 e]
            | some c =>
              rw [hv3.2 c e, List.getElem?_set_ne]
              intro hcq; exact hc ⟨c, e, hcq⟩
          rw [hv, if_neg]
          rintro (h0 | h0)
          · exact hq h0
          · have hr := J.replyPair q pid.val (hrw.1 h0)
            rw [hR0] at hr
            cases e : r0 with
            | none => rw [e] at hr; cases hr
            | some c =>
              rw [e] at hr; simp only [Option.map_some, Option.some.injEq] at hr
              exact hc ⟨c, e, hr⟩
    · -- deliveries
      rw [q3', ci]
      by_cases hq : q = pid.val
      · subst hq
        have hil : pid.val < h.ipc.inbox.val.length := by
          have : h.ipc.th.val.length = h.ipc.inbox.val.length := S.inbox; omega
        rw [List.getElem?_set_self hil]
        have e := hin; unfold ipcAbs at e; exact e.symm
      · rw [List.getElem?_set_ne (Ne.symm hq)]
    · -- owed replies
      rw [q4', alloc.vec.Vec.set_val_eq, cr]
      unfold Formal.Cap.setF
      by_cases hq : q = pid.val
      · subst hq
        rw [if_pos rfl, List.getElem?_set_self (by rw [List.length_set]; exact hRl)]
        rfl
      · rw [if_neg hq, List.getElem?_set_ne (Ne.symm hq), hci, List.getElem?_set_ne (Ne.symm hq)]
    · -- tables each thread acts on
      rw [q1', alloc.vec.Vec.set_val_eq, cs]
      have hsl : pid.val < h.ipc.space.val.length := by
        have : h.ipc.th.val.length = h.ipc.space.val.length := S.space; omega
      by_cases hq : q = pid.val
      · subst hq
        rw [hci, List.getElem?_set_self hsl]
        dsimp only
        unfold spaceAbs; rw [if_pos ⟨hn, rfl⟩]
        have e := hsu; unfold ipcAbs at e; exact e.symm
      · rw [hci, List.getElem?_set_ne (Ne.symm hq)]

#print axioms close_post

end NonosExtraction.CapCoreView

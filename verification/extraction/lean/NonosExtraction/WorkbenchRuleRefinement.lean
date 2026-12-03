/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The developer workbench's decisions, on the extracted code.

`formal/Formal/Workbench.lean` proves its invariants of a model whose steps
call `spawnLabel`, `memberCaps`, `roleWord`, `spawnWord`, `maySend` and
`needsMark`. Those theorems say something about the kernel only once the
kernel's functions are shown to be those definitions. That is what this file does: each extracted
function, from src/security/workbench/rule, never fails and returns exactly
the model's answer on every input. A theorem of the model whose step uses one
of these then holds of the code that runs.

The record a workbench is kept under (rule/record.rs) is proved here directly,
against the properties the registry relies on: a grant stays within what may
be granted, revoke ends the workbench for good and empties its allowlist, pause
and resume keep everything the person granted, and the allowlist search answers
exactly whether a port is listed. The forge credential grants are proved the
same way: a grant lists its host and is taken only while the workbench
stands, revoke takes every grant, and a host name is accepted only as
lowercase letters, digits, '-' and '.'.

The answer to a consent code (rule/answer.rs): with nothing asked and nothing
held the kernel takes no key event, while a code is shown it takes every key
press, a release never marks a key held, a poster other than a trusted
keyboard driver never types the answer or moves the held mask and has its key
events dropped while a code is shown, only a key press while a code is shown
is an answer, typing never fails and keeps the answer to six digits, an
answer agrees exactly when it is all six digits of the code, and the wait
after a miss is bounded.
-/

import NonosExtraction.WorkbenchRule
import NonosExtraction.Bits
import Formal.Workbench

open Aeneas Aeneas.Std Result
open nonos_x_workbench_rule

set_option linter.hashCommand false

namespace NonosExtraction.WorkbenchRule

/-! ### The forwarding functions add nothing -/

theorem the_spawn_label_wrapper_is_its_function (c b l : Option Std.U64) (s : Bool) :
    spawn_label c b l s = rule.label.spawn_label c b l s := rfl

theorem the_member_caps_wrapper_is_its_function (r c g : Std.U64) :
    member_caps r c g = rule.caps.member_caps r c g := rfl

theorem the_role_word_wrapper_is_its_function (w : Bool) (r : Std.U64) :
    role_word w r = rule.caps.role_word w r := rfl

theorem the_may_send_wrapper_is_its_function (s r : Option Std.U64) (a v : Bool) :
    may_send s r a v = rule.send.may_send s r a v := rfl

theorem the_needs_mark_wrapper_is_its_function (o : Option Std.U64) :
    needs_mark o = rule.mark.needs_mark o := rfl

theorem the_trailer_kind_wrapper_is_its_function (t : Slice Std.U8) :
    trailer_kind t = rule.trailer.trailer_kind t := rfl

theorem the_deliverable_wrapper_is_its_function (a b : Std.U64) :
    deliverable a b = rule.send.deliverable a b := rfl

/-! ### The extracted functions are the model's -/

/-- The extracted label, in the model's terms: `none` is a refusal. -/
def asModel : rule.label.SpawnLabel → Option (Option Nat)
  | .Refused => none
  | .Unlabelled => some none
  | .Member w => some (some w.val)

private theorem u64_eq_iff (a b : Std.U64) : a = b ↔ a.val = b.val :=
  ⟨fun h => h ▸ rfl, fun h => UScalar.eq_of_val_eq h⟩

/-- `spawn_label` is `Formal.Workbench.spawnLabel`: the union of the caller's
    and the beneficiary's labels, refused across two workbenches, and a shell
    launch only when neither is a member. -/
theorem spawn_label_is_the_model (c b l : Option Std.U64) (s : Bool) :
    (spawn_label c b l s >>= fun r => ok (asModel r)) =
      ok (Formal.Workbench.spawnLabel (c.map (·.val)) (b.map (·.val)) (l.map (·.val)) s) := by
  cases c with
  | none =>
      cases b with
      | none => cases l <;> cases s <;> rfl
      | some y => cases l <;> cases s <;> rfl
  | some x =>
      cases b with
      | none => cases l <;> cases s <;> rfl
      | some y =>
          by_cases h : x = y
          · subst h
            cases l <;> cases s <;>
              simp [spawn_label, rule.label.spawn_label, asModel, bind_tc_ok,
                Formal.Workbench.spawnLabel, Formal.Workbench.unionLabel]
          · have hv : x.val ≠ y.val := fun e => h (UScalar.eq_of_val_eq e)
            cases l <;> cases s <;>
              simp [spawn_label, rule.label.spawn_label, asModel, bind_tc_ok, h, hv,
                Formal.Workbench.spawnLabel, Formal.Workbench.unionLabel]

/-- The member cut is `Formal.Workbench.memberCaps` on the words' values. -/
theorem member_caps_is_the_model (r c g : Std.U64) :
    ∃ x, member_caps r c g = ok x ∧
      x.val = Formal.Workbench.memberCaps r.val c.val g.val := by
  refine ⟨_, rfl, ?_⟩
  simp [Formal.Workbench.memberCaps, UScalar.val_and, UScalar.val_or]

/-- The bit the role rule strikes is the model's `capWorkbench`. -/
theorem workbench_val : ∃ w, rule.caps.WORKBENCH = ok w ∧ w.val = 2 ^ Formal.Workbench.capWorkbench := by
  refine ⟨_, by simp [rule.caps.WORKBENCH]; rfl, by decide⟩

/-- Outside the workbench role the rule strikes the workbench bit and keeps
    every other bit asked for: the model's `roleWord .other`. -/
theorem role_word_other_is_the_model (r : Std.U64) :
    ∃ x, role_word false r = ok x ∧
      x.val = Formal.Workbench.roleWord .other r.val := by
  obtain ⟨w, hw, hwv⟩ := workbench_val
  refine ⟨r &&& ~~~w, ?_, ?_⟩
  · simp only [role_word, rule.caps.role_word, hw, Bool.false_eq_true, if_false, lift,
      bind_tc_ok]
  · apply Nat.eq_of_testBit_eq
    intro i
    change _ = Formal.has (Formal.excess r.val
      (Formal.Workbench.bit Formal.Workbench.capWorkbench)) i
    rw [Formal.has_excess, Formal.Workbench.has_bit, UScalar.val_and, Nat.testBit_and,
      Bits.testBit_val_not, hwv, Nat.testBit_two_pow]
    unfold Formal.has
    by_cases hi : i < 64
    · simp [hi, UScalarTy.numBits]
    · have := Bits.testBit_val_high r i (by simp [UScalarTy.numBits]; omega)
      simp [hi, this, UScalarTy.numBits]

/-- In the workbench role the word is the role's own, the model's
    `wbRoleCaps`: CoreExec, IPC, Memory, ForeignExec and Workbench. -/
theorem role_word_workbench_is_the_model (r : Std.U64) :
    ∃ x, role_word true r = ok x ∧
      x.val = Formal.Workbench.roleWord .appLinuxWorkbench r.val := by
  refine ⟨_, by simp [role_word, rule.caps.role_word, rule.caps.WB_ROLE_CAPS,
    rule.caps.CORE_EXEC, rule.caps.IPC, rule.caps.MEMORY, rule.caps.FOREIGN_EXEC,
    rule.caps.WORKBENCH]; rfl, ?_⟩
  simp only [Formal.Workbench.roleWord]
  decide

/-- Nothing reaches a revoked workbench, and a member reaches only its own
    workbench or an endpoint on its list: the model's `send` precondition,
    with the allowlist lookup done outside, as the kernel does it. -/
theorem may_send_is_the_model (s r : Option Std.U64) (q : Nat)
    (allow : Formal.Workbench.WbId → List Formal.Workbench.Pid) (v : Bool) :
    may_send s r (match s with | some b => (allow b.val).contains q | none => false) v =
      ok (!v && Formal.Workbench.maySend (s.map (·.val)) (r.map (·.val)) q allow) := by
  cases v with
  | true => cases s <;> rfl
  | false =>
      cases s with
      | none => rfl
      | some x =>
          cases r with
          | none => simp [may_send, rule.send.may_send, Formal.Workbench.maySend]
          | some y =>
              by_cases h : y = x
              · subst h
                simp [may_send, rule.send.may_send, Formal.Workbench.maySend]
              · have hv : y.val ≠ x.val := fun e => h (UScalar.eq_of_val_eq e)
                simp [may_send, rule.send.may_send, Formal.Workbench.maySend, h, hv]

/-- The mark follows the label: `Formal.Workbench.needsMark`. -/
theorem needs_mark_is_the_model (o : Option Std.U64) :
    needs_mark o = ok (Formal.Workbench.needsMark (o.map (·.val))) := by
  cases o <;> rfl

/-- A queued message is taken only under its sender's current generation. -/
theorem deliverable_iff (a b : Std.U64) : deliverable a b = ok (decide (a = b)) := rfl

/-- A trailer shorter than the magic is never read as a workbench tag, so no
    truncated prefix of one can reach the workbench path or be mistaken for it. -/
theorem short_trailer_is_other (t : Slice Std.U8) (h : t.length < 8) :
    trailer_kind t = ok .Other := by
  have : Slice.len t < 8#usize := by
    simp only [Slice.len, UScalar.lt_equiv]; simpa using h
  simp [trailer_kind, rule.trailer.trailer_kind, this]

/-! ### The record: what the person may change, and what revoke ends -/

open rule.record in
/-- A grant is taken only while the workbench stands and only within what may
    be granted, and it changes nothing of the record but its grants. -/
theorem grant_taken_only_within (r r' : Record) (g gr : Std.U64)
    (h : record_grant r g gr = ok (.Ok r')) :
    r.revoked = false ∧ g.val &&& (~~~gr).val = 0 ∧ r' = { r with grants := g } := by
  simp only [record_grant, rule.record.grant, lift, bind_tc_ok] at h
  split at h
  · simp at h
  · split at h
    · simp at h
    · rename_i hr hz
      simp at h hz
      exact ⟨by simpa using hr, hz, h.symm⟩

private theorem and_not_zero (x : Std.U64) : (x &&& ~~~0#u64) = x := by
  apply UScalar.eq_of_val_eq
  apply Nat.eq_of_testBit_eq
  intro i
  rw [UScalar.val_and, Nat.testBit_and, Bits.testBit_val_not]
  by_cases hi : i < 64
  · simp [hi, UScalarTy.numBits]
  · have := Bits.testBit_val_high x i (by simp [UScalarTy.numBits]; omega)
    simp [hi, this, UScalarTy.numBits]

/-- With nothing grantable, as `rule::caps::GRANTABLE` is today, every
    non-empty grant is refused. -/
theorem nothing_grantable_refuses (r : rule.record.Record) (g : Std.U64) (hg : g ≠ 0#u64) :
    ∃ e, record_grant r g 0#u64 = ok (.Err e) := by
  simp only [record_grant, rule.record.grant, lift, bind_tc_ok]
  split
  · exact ⟨_, rfl⟩
  · rw [and_not_zero]
    simp [hg]

/-- Revoke ends the workbench: revoked and stopped, no grants, an empty
    allowlist, and the epoch tags were minted under retired, by one unless it
    has already reached the top. The generation moves the same way, so every
    message queued before is dropped. -/
theorem revoke_ends (r : rule.record.Record) :
    ∃ r', record_revoke r = ok r' ∧ r'.revoked = true ∧ r'.paused = true ∧
      r'.grants = 0#u64 ∧ r'.allowed = 0#usize ∧
      r'.epoch.val = min (r.epoch.val + 1) (2 ^ 64 - 1) ∧
      r'.generation.val = min (r.generation.val + 1) (2 ^ 64 - 1) := by
  have he := r.epoch.hBounds
  have hg := r.generation.hBounds
  simp only [UScalarTy.U64_numBits_eq] at he hg
  refine ⟨_, rfl, rfl, rfl, rfl, rfl, ?_, ?_⟩ <;>
  · simp only [core.num.U64.saturating_add, UScalar.saturating_add, UScalar.max,
      UScalarTy.U64_numBits_eq]
    show (BitVec.ofNat 64 _).toNat = _
    rw [BitVec.toNat_ofNat]
    have h1 : (1#u64 : Std.U64).val = 1 := rfl
    simp only [h1]
    omega

/-- Revoke is final: once revoked, nothing grants, allows or resumes again. -/
theorem revoked_is_final (r : rule.record.Record) (h : r.revoked = true) (g gr : Std.U64)
    (p : Std.U32) :
    record_grant r g gr = ok (.Err .Revoked) ∧
    record_allow r p = ok (.Err .Revoked) ∧
    record_resume r = ok (.Err .Revoked) := by
  simp [record_grant, rule.record.grant, record_allow, rule.record.allow, record_resume,
    rule.record.resume, h]

/-- Pause stops the members and keeps everything the person granted: epoch,
    grants and allowlist. Only the generation moves, so queued sends drop. -/
theorem pause_keeps (r : rule.record.Record) :
    ∃ r', record_pause r = ok r' ∧ r'.paused = true ∧ r'.revoked = r.revoked ∧
      r'.epoch = r.epoch ∧ r'.grants = r.grants ∧ r'.allow = r.allow ∧
      r'.allowed = r.allowed :=
  ⟨_, rfl, rfl, rfl, rfl, rfl, rfl, rfl⟩

/-- Resume undoes only the pause: the epoch, generation, grants and allowlist
    are those the workbench had. -/
theorem resume_keeps (r r' : rule.record.Record) (h : record_resume r = ok (.Ok r')) :
    r.revoked = false ∧ r' = { r with paused := false } := by
  simp only [record_resume, rule.record.resume] at h
  split at h
  · simp at h
  · rename_i hr; simp at h; exact ⟨by simpa using hr, h.symm⟩

/-- Ports the record allows: one of the first `allowed` entries, never port 0. -/
def listed (r : rule.record.Record) (p : Std.U32) (from_ : Nat) : Prop :=
  ∃ j, from_ ≤ j ∧ j < r.allowed.val ∧ j < 16 ∧ r.allow.val[j]? = some p

/-- The extracted search walks the listed entries and answers whether the port
    is among them. -/
theorem allows_loop_spec (r : rule.record.Record) (p : Std.U32) (i : Std.Usize) :
    rule.record.allows_loop r p i ⦃ b => b = true ↔ listed r p i.val ⦄ := by
  unfold rule.record.allows_loop
  apply loop.spec_decr_nat
    (measure := fun (k : Std.Usize) => 16 - k.val)
    (inv := fun (k : Std.Usize) => i.val ≤ k.val ∧
      ∀ j, i.val ≤ j → j < k.val → r.allow.val[j]? ≠ some p)
  · intro k ⟨hik, hnone⟩
    unfold rule.record.allows_loop.body
    simp only [rule.record.MAX_ALLOWED]
    split
    · split
      · have hl : r.allow.val.length = 16 := by simp
        step*
        · simp only [listed, true_iff]
          refine ⟨k.val, hik, by scalar_tac, by scalar_tac, ?_⟩
          rw [List.getElem?_eq_getElem (by scalar_tac)]
          simp_all
        · refine ⟨by scalar_tac, fun j h1 h2 => ?_, by scalar_tac⟩
          by_cases hj : j = k.val
          · have hne : i1 ≠ p := by assumption
            subst hj
            rw [List.getElem?_eq_getElem (by scalar_tac), ← i1_post]
            exact fun e => hne (Option.some.inj e)
          · exact hnone j h1 (by scalar_tac)
      · simp only [WP.spec_ok, Bool.false_eq_true, false_iff, listed, not_exists, not_and]
        intro j h1 h2 h3 h4
        rename_i h16
        exact hnone j h1 (by scalar_tac) h4
    · simp only [WP.spec_ok, Bool.false_eq_true, false_iff, listed, not_exists, not_and]
      intro j h1 h2 h3 h4
      exact hnone j h1 (by scalar_tac) h4
  · exact ⟨le_refl _, fun j h1 h2 => absurd h2 (by omega)⟩

/-- Port 0 is never allowed, and otherwise a port is allowed exactly when it
    is on the list. -/
theorem allows_iff (r : rule.record.Record) (p : Std.U32) :
    record_allows r p ⦃ b => b = true ↔ (p ≠ 0#u32 ∧ listed r p 0) ⦄ := by
  unfold record_allows rule.record.allows
  split
  · simp_all
  · rename_i hp
    have := allows_loop_spec r p 0#usize
    simpa [hp] using this

/-- A revoked workbench reaches nothing outside itself. -/
theorem revoked_allows_nothing (r : rule.record.Record) (p : Std.U32) :
    ∃ r', record_revoke r = ok r' ∧ record_allows r' p ⦃ b => b = false ⦄ := by
  obtain ⟨r', h, -, -, -, ha, -⟩ := revoke_ends r
  refine ⟨r', h, ?_⟩
  have := allows_iff r' p
  apply WP.spec_mono this
  intro b hb
  cases b
  · rfl
  · obtain ⟨-, j, -, hj, -⟩ := hb.mp rfl
    simp [ha] at hj

/-! ### The word a process installs with -/

theorem the_spawn_word_wrapper_is_its_function (w : Bool) (r : Std.U64) (g : Option Std.U64) :
    spawn_word w r g = rule.caps.spawn_word w r g := rfl

/-- The member ceiling is the model's `wbCeiling`. -/
theorem wb_ceiling_val :
    ∃ c, rule.caps.WB_CEILING = ok c ∧ c.val = Formal.Workbench.wbCeiling := by
  refine ⟨_, by simp [rule.caps.WB_CEILING, rule.caps.WB_ROLE_CAPS, rule.caps.CORE_EXEC,
    rule.caps.IPC, rule.caps.MEMORY, rule.caps.FOREIGN_EXEC, rule.caps.WORKBENCH]; rfl, ?_⟩
  decide

/-- Outside the workbench role, `spawn_word` is the model's `spawnWord` for
    any state whose grants for the label's workbench are the grants the kernel
    read from its registry: the workbench bit struck, and a member cut to the
    ceiling and those grants. -/
theorem spawn_word_is_the_model (s : Formal.Workbench.WState)
    (lbl : Option Formal.Workbench.WbId) (r : Std.U64) (g : Option Std.U64)
    (hg : g.map (·.val) = lbl.map s.grants) :
    ∃ x, spawn_word false r g = ok x ∧
      x.val = Formal.Workbench.spawnWord s lbl .other r.val := by
  obtain ⟨w, hw, hwv⟩ := role_word_other_is_the_model r
  rw [the_role_word_wrapper_is_its_function] at hw
  cases g with
  | none =>
      cases lbl with
      | none =>
          exact ⟨w, by simp [spawn_word, rule.caps.spawn_word, hw],
            by simpa [Formal.Workbench.spawnWord] using hwv⟩
      | some b => simp at hg
  | some y =>
      cases lbl with
      | none => simp at hg
      | some b =>
          simp only [Option.map_some, Option.some.injEq] at hg
          obtain ⟨c, hc, hcv⟩ := wb_ceiling_val
          refine ⟨w &&& (c ||| y), ?_, ?_⟩
          · simp [spawn_word, rule.caps.spawn_word, hw, hc, rule.caps.member_caps, lift]
          · simp only [Formal.Workbench.spawnWord, Formal.Workbench.memberCaps,
              UScalar.val_and, UScalar.val_or, hwv, hcv, hg]

/-- A workbench takes new members exactly when it is neither revoked nor paused. -/
theorem admits_members_iff (r : rule.record.Record) :
    record_admits_members r = ok (!r.revoked && !r.paused) := by
  unfold record_admits_members rule.record.admits_members
  cases r.revoked <;> cases r.paused <;> rfl

/-! ### The send decision with the registry's answers -/

theorem the_may_reach_wrapper_is_its_function (f t : Option Std.U64)
    (fr tr : Option rule.record.Record) (ps : Slice Std.U32) :
    may_reach f t fr tr ps = rule.send.may_reach f t fr tr ps := rfl

@[local step]
private theorem allows_step (r : rule.record.Record) (p : Std.U32) :
    rule.record.allows r p ⦃ b => b = true ↔ (p ≠ 0#u32 ∧ listed r p 0) ⦄ :=
  allows_iff r p

/-- One of `ports`, from the `from_`-th on, is on the record's list. -/
def anyListed (r : rule.record.Record) (ports : Slice Std.U32) (from_ : Nat) : Prop :=
  ∃ j, from_ ≤ j ∧ ∃ p, ports.val[j]? = some p ∧ p ≠ 0#u32 ∧ listed r p 0

theorem allows_any_loop_spec (r : rule.record.Record) (ports : Slice Std.U32) (i : Std.Usize) :
    rule.send.allows_any_loop r ports i ⦃ b => b = true ↔ anyListed r ports i.val ⦄ := by
  unfold rule.send.allows_any_loop
  apply loop.spec_decr_nat
    (measure := fun (k : Std.Usize) => ports.length + 1 - k.val)
    (inv := fun (k : Std.Usize) => i.val ≤ k.val ∧
      ∀ j, i.val ≤ j → j < k.val → ∀ p, ports.val[j]? = some p → ¬ (p ≠ 0#u32 ∧ listed r p 0))
  · intro k ⟨hik, hnone⟩
    unfold rule.send.allows_any_loop.body
    step*
    · simp only [true_iff, anyListed]
      exact ⟨k.val, hik, i2, by rw [i2_post]; simp, by simp_all⟩
    · refine ⟨by scalar_tac, fun j h1 h2 p hp => ?_, by scalar_tac⟩
      by_cases hj : j = k.val
      · subst hj
        rw [List.getElem?_eq_getElem (by scalar_tac)] at hp
        have : i2 = p := by rw [i2_post]; exact Option.some.inj hp
        subst this
        simp_all
      · exact hnone j h1 (by scalar_tac) p hp
    · simp only [Bool.false_eq_true, false_iff, anyListed, not_exists, not_and]
      intro j h1 p hp hl hlist
      have hj : j < k.val := by
        obtain ⟨hlt, -⟩ := List.getElem?_eq_some_iff.mp hp
        scalar_tac
      exact hnone j h1 hj p hp ⟨hl, hlist⟩
  · exact ⟨le_refl _, fun j h1 h2 => absurd h2 (by omega)⟩

@[local step]
private theorem allows_any_step (r : rule.record.Record) (ports : Slice Std.U32) :
    rule.send.allows_any r ports ⦃ b => b = true ↔ anyListed r ports 0 ⦄ :=
  allows_any_loop_spec r ports 0#usize

/-- The decision with the registry's answers in hand, in the model's terms:
    nothing reaches a labelled receiver whose workbench is revoked or gone;
    otherwise an unlabelled sender reaches anything, and a member reaches its
    own workbench and any receiver serving a port its record lists. -/
theorem may_reach_spec (f t : Option Std.U64) (fr tr : Option rule.record.Record)
    (ports : Slice Std.U32) :
    may_reach f t fr tr ports ⦃ b => b = true ↔
      (¬ (t.isSome ∧ (tr.map (·.revoked)).getD true = true) ∧
        (f = none ∨ (f.isSome ∧ t = f) ∨
          ∃ r, f.isSome ∧ fr = some r ∧ anyListed r ports 0)) ⦄ := by
  unfold may_reach rule.send.may_reach
  rcases t with _ | y <;> rcases tr with _ | rt <;> rcases f with _ | x <;>
    rcases fr with _ | rf <;>
    simp only [bind_tc_ok, rule.send.may_send] <;> step* <;> simp_all

/-! ### Credential grants and host names -/

private theorem allM_eq_u8 (l1 l2 : List Std.U8) (h : l1.length = l2.length) :
    List.allM (fun (xy : Std.U8 × Std.U8) => ok (decide (xy.1.val = xy.2.val))) (List.zip l1 l2)
      = ok (decide (l1 = l2)) := by
  induction l1 generalizing l2 with
  | nil => cases l2 <;> simp_all [List.allM] <;> rfl
  | cons x xs ih =>
    cases l2 with
    | nil => simp at h
    | cons y ys =>
      simp only [List.length_cons, Nat.add_right_cancel_iff] at h
      by_cases hxy : x = y
      · subst hxy
        simp [List.allM, ih ys h]
      · have hv : x.val ≠ y.val := fun e => hxy (UScalar.eq_of_val_eq e)
        simp [List.allM, hv, hxy]
        rfl

/-- Comparing two 32-byte hashes is plain equality. -/
theorem hash_eq (a b : Array Std.U8 32#usize) :
    core.array.equality.PartialEqArray.eq core.cmp.PartialEqU8 a b = ok (decide (a.val = b.val)) := by
  unfold core.array.equality.PartialEqArray.eq
  have hl : a.length = b.length := by simp
  rw [if_pos hl]
  simp only [core.cmp.PartialEqU8, liftFun2, core.cmp.impls.PartialEqU8.ne, bind_tc_ok]
  have := allM_eq_u8 a.val b.val (by simpa using hl)
  simpa using this

@[local step]
private theorem hash_eq_step (a b : Array Std.U8 32#usize) :
    core.array.equality.PartialEqArray.eq core.cmp.PartialEqU8 a b ⦃ r =>
      r = decide (a.val = b.val) ⦄ := by
  rw [hash_eq]; simp

/-- The hosts the record grants a credential for, from the `from_`-th on. -/
def credListed (r : rule.record.Record) (h : Array Std.U8 32#usize) (from_ : Nat) : Prop :=
  ∃ j, from_ ≤ j ∧ j < r.cred_count.val ∧ j < 8 ∧ r.creds.val[j]? = some h

theorem cred_granted_loop_spec (r : rule.record.Record) (h : Array Std.U8 32#usize)
    (i : Std.Usize) :
    rule.record.cred_granted_loop r h i ⦃ b => b = true ↔ credListed r h i.val ⦄ := by
  unfold rule.record.cred_granted_loop
  apply loop.spec_decr_nat
    (measure := fun (k : Std.Usize) => 8 - k.val)
    (inv := fun (k : Std.Usize) => i.val ≤ k.val ∧
      ∀ j, i.val ≤ j → j < k.val → r.creds.val[j]? ≠ some h)
  · intro k ⟨hik, hnone⟩
    unfold rule.record.cred_granted_loop.body
    simp only [rule.record.MAX_CREDS]
    split
    · split
      · have hl : r.creds.val.length = 8 := by simp
        step*
        · have hb : b = true := by assumption
          have heq : a = h := Subtype.ext (by simpa [b_post] using hb)
          simp only [credListed, true_iff]
          refine ⟨k.val, hik, by scalar_tac, by scalar_tac, ?_⟩
          rw [List.getElem?_eq_getElem (by scalar_tac), ← a_post, heq]
        · have hb : ¬ b = true := by assumption
          refine ⟨by scalar_tac, fun j h1 h2 => ?_, by scalar_tac⟩
          by_cases hj : j = k.val
          · subst hj
            rw [List.getElem?_eq_getElem (by scalar_tac), ← a_post]
            intro e
            apply hb
            rw [b_post, Option.some.inj e]
            simp
          · exact hnone j h1 (by scalar_tac)
      · simp only [WP.spec_ok, Bool.false_eq_true, false_iff, credListed, not_exists, not_and]
        intro j h1 h2 h3 h4
        exact hnone j h1 (by scalar_tac) h4
    · simp only [WP.spec_ok, Bool.false_eq_true, false_iff, credListed, not_exists, not_and]
      intro j h1 h2 h3 h4
      exact hnone j h1 (by scalar_tac) h4
  · exact ⟨le_refl _, fun j h1 h2 => absurd h2 (by omega)⟩

@[local step]
private theorem cred_granted_step (r : rule.record.Record) (h : Array Std.U8 32#usize) :
    rule.record.cred_granted r h ⦃ b => b = true ↔ credListed r h 0 ⦄ := by
  unfold rule.record.cred_granted
  exact cred_granted_loop_spec r h 0#usize

/-- The members hold a credential grant for a host exactly when its hash is
    among the record's listed grants. -/
theorem cred_granted_iff (r : rule.record.Record) (h : Array Std.U8 32#usize) :
    record_cred_granted r h ⦃ b => b = true ↔ credListed r h 0 ⦄ :=
  cred_granted_step r h

private theorem grant_cred_spec (r : rule.record.Record) (h : Array Std.U8 32#usize) :
    rule.record.grant_cred r h ⦃ res => ∀ r', res = .Ok r' →
      r.revoked = false ∧ credListed r' h 0 ⦄ := by
  unfold rule.record.grant_cred
  simp only [rule.record.MAX_CREDS]
  split
  · simp
  · rename_i hrv
    have hrv' : r.revoked = false := by simpa using hrv
    step*
    all_goals intro r' e
    all_goals simp at e
    all_goals try subst e
    all_goals refine ⟨hrv', ?_⟩
    all_goals first
      | assumption
      | exact ⟨r.cred_count.val, Nat.zero_le _, by scalar_tac, by scalar_tac,
          by
            have hl : (↑r.creds : List (Array Std.U8 32#usize)).length = 8 := by simp
            simp only [a_post, Array.set_val_eq]
            rw [List.getElem?_set_self (by scalar_tac)]⟩

/-- A credential grant is taken only while the workbench stands, and once
    taken the host is listed. -/
theorem grant_cred_lists (r r' : rule.record.Record) (h : Array Std.U8 32#usize)
    (hg : record_grant_cred r h = ok (.Ok r')) :
    r.revoked = false ∧ credListed r' h 0 := by
  obtain ⟨res, hres, hp⟩ := WP.spec_imp_exists (grant_cred_spec r h)
  have : record_grant_cred r h = rule.record.grant_cred r h := rfl
  rw [this, hres] at hg
  simp only [ok.injEq] at hg
  exact hp r' hg

/-- A revoked workbench holds no credential grant, so the keyring releases
    nothing sealed to its identity. -/
theorem revoked_grants_no_cred (r : rule.record.Record) (h : Array Std.U8 32#usize) :
    ∃ r', record_revoke r = ok r' ∧ record_cred_granted r' h ⦃ b => b = false ⦄ := by
  refine ⟨_, rfl, ?_⟩
  apply WP.spec_mono (cred_granted_iff _ h)
  intro b hb
  cases b
  · rfl
  · obtain ⟨j, -, hj, -⟩ := hb.mp rfl
    simp at hj

/-- A byte a normalised host may hold: a lowercase letter, a digit, `-`
    or `.`. -/
def hostByte (c : Std.U8) : Prop :=
  (97 ≤ c.val ∧ c.val ≤ 122) ∨ (48 ≤ c.val ∧ c.val ≤ 57) ∨ c.val = 45 ∨ c.val = 46

@[local step]
theorem host_byte_spec (b : Std.U8) :
    rule.host.host_byte b ⦃ o => ∀ c, o = some c → hostByte c ⦄ := by
  unfold rule.host.host_byte
  repeat' split
  all_goals first
    | (step*; intro c e; simp at e; subst e; unfold hostByte; scalar_tac)
    | (intro c e; simp at e; subst e; unfold hostByte; first | scalar_tac | simp_all | omega)
    | (intro c e; simp at e)
    | skip

/-- Every byte the normalisation writes is one a host may hold, and it
    accepts a name only at its full length: no separator, port or path can
    reach a grant through it. -/
theorem normal_host_loop_spec (raw : Slice Std.U8) (out : Array Std.U8 253#usize) (i : Std.Usize)
    (label : Std.Usize) (prev : Std.U8)
    (hraw : raw.length ≤ 253) (hi : i.val ≤ raw.length) (hlab : label.val ≤ 63)
    (hinv : ∀ j < i.val, ∃ c, out.val[j]? = some c ∧ hostByte c) :
    rule.host.normal_host_loop raw out i label prev ⦃ res => ∀ n, res.1 = some n →
      n.val = raw.length ∧ ∀ j < n.val, ∃ c, res.2.val[j]? = some c ∧ hostByte c ⦄ := by
  unfold rule.host.normal_host_loop
  apply loop.spec_decr_nat
    (measure := fun (st : (Array Std.U8 253#usize) × Std.Usize × Std.Usize × Std.U8) =>
      raw.length - st.2.1.val)
    (inv := fun (st : (Array Std.U8 253#usize) × Std.Usize × Std.Usize × Std.U8) =>
      st.2.1.val ≤ raw.length ∧ st.2.2.1.val ≤ 63 ∧
        ∀ j < st.2.1.val, ∃ c, st.1.val[j]? = some c ∧ hostByte c)
  · intro ⟨arr, k, lab, pv⟩ ⟨hk, hlb, hall⟩
    simp only at hk hlb hall
    have hl : arr.val.length = 253 := by simp
    unfold rule.host.normal_host_loop.body
    simp only [rule.host.MAX_LABEL]
    step*
    all_goals first
      | scalar_tac
      | (intro n e
         simp only [Option.some.injEq] at e
         subst e
         exact ⟨by simp, fun j hj => hall j (by simp at *; scalar_tac)⟩)
      | (refine ⟨by scalar_tac, by scalar_tac, fun j hj => ?_, by scalar_tac⟩
         rw [a_post, Array.set_val_eq]
         by_cases hjk : j = k.val
         · subst hjk
           rw [List.getElem?_set_self (by scalar_tac)]
           refine ⟨_, rfl, ?_⟩
           first
             | exact o_post _ (by assumption)
             | (subst_vars; unfold hostByte; simp)
         · rw [List.getElem?_set_ne (fun e => hjk e.symm)]
           exact hall j (by scalar_tac))
  · exact ⟨hi, hlab, hinv⟩

/-- A host is accepted only at its full length, from 1 to 253 bytes, and
    every byte it is written as is a lowercase letter, a digit, `-` or `.`:
    the same spelling the grant was made under, and nothing else. -/
theorem normal_host_spec (raw : Slice Std.U8) (out : Array Std.U8 253#usize) :
    normal_host raw out ⦃ res => ∀ n, res.1 = some n →
      n.val = raw.length ∧ 1 ≤ n.val ∧ n.val ≤ 253 ∧
      ∀ j < n.val, ∃ c, res.2.val[j]? = some c ∧ hostByte c ⦄ := by
  unfold normal_host rule.host.normal_host
  step*
  all_goals first
    | (intro n e; simp at e; done)
    | (have hle : raw.length ≤ 253 := by simp [rule.host.MAX_HOST] at *; scalar_tac
       have hne : raw.length ≠ 0 := by intro h0; simp_all
       apply WP.spec_mono (normal_host_loop_spec raw out 0#usize 0#usize 46#u8 hle (by simp) (by simp) (by simp))
       intro res hres n e
       obtain ⟨h1, h2⟩ := hres n e
       exact ⟨h1, by omega, by omega, h2⟩)

/-! ### The answer to a consent code (rule/answer.rs) -/

theorem the_answer_take_wrapper_is_its_function (k : Std.U16) (c : Std.U32) (a : Bool) (h : Std.U16) :
    answer_take k c a h = rule.answer.take k c a h := rfl
theorem the_answer_route_wrapper_is_its_function (t : Bool) (k : Std.U16) (c : Std.U32) (a : Bool)
    (h : Std.U16) : answer_route t k c a h = rule.answer.route t k c a h := rfl
theorem the_answer_edit_wrapper_is_its_function (e : rule.answer.Entry) (c : Std.U32) :
    answer_edit e c = rule.answer.edit e c := rfl
theorem the_answer_agrees_wrapper_is_its_function (e : rule.answer.Entry) (c : Std.U32) :
    answer_agrees e c = rule.answer.agrees e c := rfl
theorem the_answer_wait_ms_wrapper_is_its_function (m : Std.U32) :
    answer_wait_ms m = rule.answer.wait_ms m := rfl
theorem the_answer_code_of_wrapper_is_its_function (d : Std.U32) :
    answer_code_of d = rule.answer.code_of d := rfl
theorem the_answer_lapsed_wrapper_is_its_function (n e : Std.U64) :
    answer_lapsed n e = rule.answer.lapsed n e := rfl

/-- A well-formed answer: at most six digits, and no larger than they say. -/
def entryOk (e : rule.answer.Entry) : Prop := e.len.val ≤ 6 ∧ e.value.val < 10 ^ e.len.val

/-- From a well-formed answer, a key press never fails and leaves a
    well-formed answer; Enter gives the answer as it stands. -/
theorem edit_spec (e : rule.answer.Entry) (c : Std.U32) (h : entryOk e) :
    rule.answer.edit e c ⦃ s => match s with
      | .Typing e' => entryOk e'
      | .Submit e' => e' = e
      | .Cancel => True ⦄ := by
  obtain ⟨hl, hv⟩ := h
  have hv6 : e.value.val < 1000000 := by
    have : 10 ^ e.len.val ≤ 10 ^ 6 := Nat.pow_le_pow_right (by norm_num) hl
    omega
  unfold rule.answer.edit rule.answer.DIGITS
  repeat' split
  all_goals (try step*)
  all_goals (try simp only [entryOk] at *)
  all_goals first
    | exact ⟨hl, hv⟩
    | (have hc : c.val ≤ 57 := by scalar_tac
       have hp : 10 ^ (e.len.val + 1) = 10 ^ e.len.val * 10 := pow_succ _ _
       rw [i3_post, hp]
       refine ⟨by scalar_tac, ?_⟩
       rw [i2_post, i_post, i1_post1]
       omega)
    | (have hp : 10 ^ e.len.val = 10 ^ (e.len.val - 1) * 10 := by
         rw [← pow_succ]; congr 1; omega
       rw [i1_post1]
       refine ⟨by omega, ?_⟩
       rw [i_post, Nat.div_lt_iff_lt_mul (by norm_num)]
       omega)

/-- Every code is six digits or fewer. -/
theorem code_of_spec (d : Std.U32) : rule.answer.code_of d ⦃ c => c.val < 1000000 ⦄ := by
  unfold rule.answer.code_of rule.answer.MODULUS
  step*

/-- An answer agrees exactly when it is all six digits of the code shown. -/
theorem agrees_iff (e : rule.answer.Entry) (c : Std.U32) :
    rule.answer.agrees e c = ok (decide (e.len.val = 6 ∧ e.value = c)) := by
  unfold rule.answer.agrees rule.answer.DIGITS
  simp only [lift, bind_tc_ok]
  by_cases hl : e.len = 6#u8
  · have hv : e.len.val = 6 := by simp [hl]
    simp [hl]
  · have hv : e.len.val ≠ 6 := fun h => hl (UScalar.eq_of_val_eq (by simpa using h))
    simp [hl, hv]

/-- The wait after a miss is never more than five minutes, and there is
    one exactly when there was a miss. -/
theorem wait_ms_spec (m : Std.U32) :
    rule.answer.wait_ms m ⦃ w => w.val ≤ 300000 ∧ (w.val = 0 ↔ m.val = 0) ⦄ := by
  unfold rule.answer.wait_ms rule.answer.LONGEST_WAIT_MS rule.answer.FIRST_WAIT_MS
  split
  · simp_all
  · split
    · simp_all
    · step*
      have hi : i.val ≤ 8 := by scalar_tac
      have hp : 2 ^ i.val ≤ 2 ^ 8 := Nat.pow_le_pow_right (by norm_num) hi
      have hp1 : 1 ≤ 2 ^ i.val := Nat.one_le_two_pow
      have hw : w.val = 1000 * 2 ^ i.val := by
        rw [w_post1, Nat.shiftLeft_eq, Nat.mod_eq_of_lt]
        rw [U64.size_def]
        simp only [U64.numBits, UScalarTy.numBits]
        omega
      refine ⟨by scalar_tac, ?_⟩
      constructor
      · intro h0; omega
      · intro h0; omega

theorem take_ignores_all_but_keys (k : Std.U16) (c : Std.U32) (a : Bool) (h : Std.U16)
    (hk : k ≠ 0#u16) (hk1 : k ≠ 1#u16) : rule.answer.take k c a h = ok (false, h) := by
  unfold rule.answer.take rule.answer.KIND_KEY_DOWN rule.answer.KIND_KEY_UP
  simp [hk, hk1]

private theorem u16_and_le (h m : Std.U16) : (h &&& m).val ≤ h.val := by
  simp only [UScalar.val_and]; exact Nat.and_le_left

/-- With no code shown and no answer key held, the kernel takes no key
    event at all: everything goes on to the input router. -/
theorem take_nothing_when_idle (k : Std.U16) (c : Std.U32) :
    rule.answer.take k c false 0#u16 ⦃ r => r = (false, 0#u16) ⦄ := by
  unfold rule.answer.take rule.answer.KIND_KEY_DOWN rule.answer.KIND_KEY_UP
  unfold rule.answer.answer_bit
  repeat' split
  all_goals (try step*)
  all_goals (try simp_all)
  all_goals exact UScalar.eq_of_val_eq (by simpa using i_post1)

/-- While a code is shown, every key press is the kernel's. -/
theorem take_every_press_while_asking (c : Std.U32) (h : Std.U16) :
    rule.answer.take 0#u16 c true h ⦃ r => r.1 = true ⦄ := by
  unfold rule.answer.take rule.answer.KIND_KEY_DOWN
  unfold rule.answer.answer_bit
  repeat' split
  all_goals (try step*)

/-- A release never marks a key held: the mask after it is no larger. -/
theorem take_release_keeps_fewer (c : Std.U32) (a : Bool) (h : Std.U16) :
    rule.answer.take 1#u16 c a h ⦃ r => r.2.val ≤ h.val ⦄ := by
  unfold rule.answer.take rule.answer.KIND_KEY_DOWN rule.answer.KIND_KEY_UP
  unfold rule.answer.answer_bit
  repeat' split
  all_goals (try step*)
  all_goals (try (rw [i2_post1, i1_post]; exact u16_and_le _ _))

/-- `take` never fails. -/
@[local step]
private theorem take_total (k : Std.U16) (c : Std.U32) (a : Bool) (h : Std.U16) :
    rule.answer.take k c a h ⦃ _ => True ⦄ := by
  unfold rule.answer.take rule.answer.answer_bit
  repeat' split
  all_goals (try step*)

/-- An untrusted poster never types the answer and never moves the held
    mask; while a code is shown its key events are dropped. -/
theorem route_untrusted (k : Std.U16) (c : Std.U32) (a : Bool) (h : Std.U16) :
    rule.answer.route false k c a h ⦃ r => r.2 = h ∧ r.1 ≠ .Answer ∧
      ((k = 0#u16 ∨ k = 1#u16) → a = true → r.1 = .Drop) ⦄ := by
  unfold rule.answer.route rule.answer.KIND_KEY_DOWN rule.answer.KIND_KEY_UP
  repeat' split
  all_goals simp_all

/-- Only a key press can be an answer, and only while a code is shown. -/
theorem route_answer_only_asked_press (t : Bool) (k : Std.U16) (c : Std.U32) (a : Bool) (h : Std.U16) :
    rule.answer.route t k c a h ⦃ r => r.1 = .Answer → t = true ∧ a = true ∧ k = 0#u16 ⦄ := by
  unfold rule.answer.route rule.answer.KIND_KEY_DOWN rule.answer.KIND_KEY_UP
  repeat' split
  all_goals (try step*)

/-- Anything that is not a key passes untouched. -/
theorem route_passes_non_keys (t : Bool) (k : Std.U16) (c : Std.U32) (a : Bool) (h : Std.U16)
    (h0 : k ≠ 0#u16) (h1 : k ≠ 1#u16) :
    rule.answer.route t k c a h = ok (.Pass, h) := by
  unfold rule.answer.route rule.answer.KIND_KEY_DOWN rule.answer.KIND_KEY_UP
  simp [h0, h1]

/-- Something lapses exactly once its time is reached. -/
theorem lapsed_iff (n u : Std.U64) : rule.answer.lapsed n u = ok (decide (u.val ≤ n.val)) := by
  unfold rule.answer.lapsed
  simp

/-! ### Axiom profile -/

#print axioms spawn_label_is_the_model
#print axioms member_caps_is_the_model
#print axioms role_word_other_is_the_model
#print axioms role_word_workbench_is_the_model
#print axioms may_send_is_the_model
#print axioms needs_mark_is_the_model
#print axioms short_trailer_is_other
#print axioms grant_taken_only_within
#print axioms nothing_grantable_refuses
#print axioms revoke_ends
#print axioms revoked_is_final
#print axioms pause_keeps
#print axioms resume_keeps
#print axioms allows_iff
#print axioms revoked_allows_nothing
#print axioms spawn_word_is_the_model
#print axioms admits_members_iff
#print axioms may_reach_spec
#print axioms cred_granted_iff
#print axioms grant_cred_lists
#print axioms revoked_grants_no_cred
#print axioms normal_host_spec
#print axioms code_of_spec
#print axioms agrees_iff
#print axioms edit_spec
#print axioms wait_ms_spec
#print axioms take_nothing_when_idle
#print axioms take_every_press_while_asking
#print axioms take_release_keeps_fewer
#print axioms route_untrusted
#print axioms route_answer_only_asked_press
#print axioms route_passes_non_keys
#print axioms lapsed_iff

end NonosExtraction.WorkbenchRule

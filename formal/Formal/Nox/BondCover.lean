/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

`Reward.lean` coverage carried into the calls of the bond (`Bond.lean`): what
is set aside, scaled, covers the scaled claim of every active machine. Every
call keeps it, so the two subtractions the contract could revert on never
do: a harvest is never above `reserved`, and a distribution never sets
aside more than its pot. Claiming rewards, slashing and forfeiting always
go through on a state the bond can reach.
-/

import Formal.Nox.BondLedger

namespace Formal.Nox.Bond

open Formal.Nox.Reward (ceilDiv owed ceilDiv_le ceilDiv_mul_ge owed_step pending_le_owed
  rebased_owes_nothing)

/-- The claim of an active machine, scaled by `A`. -/
def owedOf (acc : Nat) (m : Mach) : Nat :=
  if m.status = .active then owed A acc ⟨m.bond, m.debt⟩ else 0

/-- Coverage: `reserved`, scaled, covers every claim. -/
def Cov (s : St) : Prop := sumF (owedOf s.acc) s.ms ≤ s.reserved * A

theorem A_pos : 0 < A := by unfold A; decide

theorem pending_mul_le (acc : Nat) (m : Mach) : pending acc m * A ≤ owedOf acc m := by
  unfold pending owedOf
  split
  · exact pending_le_owed A acc ⟨m.bond, m.debt⟩
  · simp

theorem owedOf_rebased (acc : Nat) (m : Mach) :
    owedOf acc { m with debt := debtOf acc m } = 0 := by
  unfold owedOf debtOf
  split
  · rename_i h
    simp only [h, if_true]
    exact rebased_owes_nothing A acc ⟨m.bond, m.debt⟩ A_pos
  · rfl

theorem sumF_owed_step (acc p : Nat) : ∀ l : List Mach,
    sumF (owedOf (acc + p)) l ≤ sumF (owedOf acc) l + sumF actOf l * p
  | [] => by simp [sumF]
  | m :: l => by
    have ih := sumF_owed_step acc p l
    have h := owed_step A acc p ⟨m.bond, m.debt⟩
    have e : owedOf (acc + p) m ≤ owedOf acc m + actOf m * p := by
      unfold owedOf actOf
      split
      · exact h
      · simp
    simp only [sumF, Nat.add_mul]
    omega

/-- A harvest is paid in full, and once the machine is replaced by one
    owing nothing, coverage holds. -/
theorem harvest_cov {s : St} {i : Nat} {m : Mach} (C : Cov s) (hm : s.ms[i]? = some m) :
    ∃ s1, harvest s m = some s1 ∧ s1.ms = s.ms ∧ s1.acc = s.acc ∧
      ∀ m', owedOf s.acc m' = 0 → sumF (owedOf s1.acc) (s1.ms.set i m') ≤ s1.reserved * A := by
  have p1 := pending_mul_le s.acc m
  have p2 := sumF_ge (owedOf s.acc) s.ms i m hm
  have hp : pending s.acc m ≤ s.reserved := by
    have := Nat.le_trans p1 (Nat.le_trans p2 C)
    rw [Nat.mul_comm _ A, Nat.mul_comm s.reserved A] at this
    exact Nat.le_of_mul_le_mul_left this A_pos
  refine ⟨credit { s with reserved := s.reserved - pending s.acc m } m.owner (pending s.acc m),
    by unfold harvest; rw [if_pos hp], rfl, rfl, fun m' h0 => ?_⟩
  have e := sumF_set (owedOf s.acc) s.ms i m m' hm
  simp only [credit, Nat.mul_sub_right_distrib]
  unfold Cov at C
  omega

/-- A distribution always goes through and keeps coverage. -/
theorem distribute_cov {s : St} {amt : Nat} {t : Addr} (C : Cov s)
    (hA : s.totalActive = sumF actOf s.ms) :
    ∃ s', distribute s amt t = some s' ∧ s'.ms = s.ms ∧ Cov s' := by
  unfold distribute
  split
  · exact ⟨_, rfl, rfl, C⟩
  · rename_i h0
    have hT : 0 < s.totalActive := Nat.pos_of_ne_zero h0
    have hle : (amt + s.undist) * A / s.totalActive * s.totalActive ≤ (amt + s.undist) * A :=
      Nat.div_mul_le_self _ _
    have ha := ceilDiv_le _ _ A A_pos hle
    simp only
    rw [if_pos ha]
    refine ⟨_, rfl, rfl, ?_⟩
    unfold Cov at *
    simp only
    have s1 := sumF_owed_step s.acc ((amt + s.undist) * A / s.totalActive) s.ms
    have s2 := ceilDiv_mul_ge ((amt + s.undist) * A / s.totalActive * s.totalActive) A A_pos
    rw [← hA, Nat.mul_comm s.totalActive] at s1
    rw [Nat.add_mul s.reserved]
    omega

theorem harvest_cov' {s s1 : St} {i : Nat} {m : Mach} (C : Cov s) (hm : s.ms[i]? = some m)
    (h : harvest s m = some s1) : s1.ms = s.ms ∧ s1.acc = s.acc ∧
      ∀ m', owedOf s.acc m' = 0 → sumF (owedOf s1.acc) (s1.ms.set i m') ≤ s1.reserved * A := by
  obtain ⟨s2, h2, e1, e2, k⟩ := harvest_cov C hm
  rw [h] at h2; cases h2
  exact ⟨e1, e2, k⟩

/-- After a harvest, machine `i` replaced by any machine rebased keeps coverage. -/
theorem put_cov {s s1 : St} {i : Nat} {m : Mach} (C : Cov s) (hm : s.ms[i]? = some m)
    (h : harvest s m = some s1) (m' : Mach) : Cov (put s1 i m') := by
  obtain ⟨-, e2, k⟩ := harvest_cov' C hm h
  unfold Cov put
  apply k
  rw [← e2]; exact owedOf_rebased s1.acc m'

theorem distribute_cov' {s s' : St} {amt : Nat} {t : Addr} (C : Cov s)
    (hA : s.totalActive = sumF actOf s.ms) (h : distribute s amt t = some s') : Cov s' := by
  obtain ⟨s2, h2, -, C2⟩ := distribute_cov (amt := amt) (t := t) C hA
  rw [h] at h2; cases h2; exact C2

theorem take_cov {s s1 : St} {i w a : Nat} (C : Cov s) (h : take s i w = some (s1, a)) : Cov s1 := by
  unfold take at h
  split at h
  · cases h; exact C
  · rename_i m hm
    split at h
    · simp only [Option.map_eq_some'] at h
      obtain ⟨s2, h2, he⟩ := h
      cases he
      exact put_cov C hm h2 _
    · cases h; exact C

theorem take_some {s : St} (i w : Nat) (C : Cov s) : ∃ r, take s i w = some r := by
  unfold take
  split
  · exact ⟨_, rfl⟩
  · rename_i m hm
    split
    · obtain ⟨s1, h1, -⟩ := harvest_cov C hm
      rw [h1]; exact ⟨_, rfl⟩
    · exact ⟨_, rfl⟩

theorem takeAll_cov : ∀ (ts : List (Nat × Nat)) (s s1 : St) (t : Nat), Cov s →
    takeAll s ts = some (s1, t) → Cov s1
  | [], s, s1, t, C, h => by simp [takeAll] at h; obtain ⟨rfl, rfl⟩ := h; exact C
  | (i, w) :: ts, s, s1, t, C, h => by
    simp only [takeAll, Option.bind_eq_some, Option.map_eq_some'] at h
    obtain ⟨⟨s2, a⟩, h2, ⟨s3, b⟩, h3, he⟩ := h
    simp only [Prod.mk.injEq] at he
    obtain ⟨rfl, rfl⟩ := he
    exact takeAll_cov ts s2 s3 b (take_cov C h2) h3

theorem takeAll_some : ∀ (ts : List (Nat × Nat)) (s : St), Cov s → ∃ r, takeAll s ts = some r
  | [], _, _ => ⟨_, rfl⟩
  | (i, w) :: ts, s, C => by
    obtain ⟨⟨s1, a⟩, h1⟩ := take_some i w C
    obtain ⟨⟨s2, b⟩, h2⟩ := takeAll_some ts s1 (take_cov C h1)
    exact ⟨(s2, a + b), by simp [takeAll, h1, h2]⟩

theorem creditAll_fields (v : Nat) : ∀ (ws : List Addr) (s : St),
    (creditAll s v ws).ms = s.ms ∧ (creditAll s v ws).acc = s.acc ∧
      (creditAll s v ws).reserved = s.reserved ∧ (creditAll s v ws).totalActive = s.totalActive
  | [], _ => ⟨rfl, rfl, rfl, rfl⟩
  | w :: ws, s => creditAll_fields v ws (credit s w v)

theorem distribute_some (s : St) (amt : Nat) (t : Addr) : ∃ s', distribute s amt t = some s' := by
  unfold distribute
  split
  · exact ⟨_, rfl⟩
  · have hle : (amt + s.undist) * A / s.totalActive * s.totalActive ≤ (amt + s.undist) * A :=
      Nat.div_mul_le_self _ _
    simp only
    rw [if_pos (ceilDiv_le _ _ A A_pos hle)]
    exact ⟨_, rfl⟩

theorem step_cov {s s' : St} {op : Op} (G : Good s) (C : Cov s) (h : step s op = some s') :
    Cov s' := by
  unfold Good at G
  cases op with
  | register owner amt =>
    simp only [step, Option.some.injEq] at h; subst h
    unfold Cov at *
    have e := owedOf_rebased s.acc ⟨owner, amt, .active, 0⟩
    simp only [sumF_append] at e ⊢
    omega
  | topUp i amt | requestExit i =>
    simp only [step] at h
    split at h
    · rename_i m hm
      split at h
      · simp only [Option.map_eq_some'] at h
        obtain ⟨s1, h1, rfl⟩ := h
        exact put_cov C hm h1 _
      · cases h
    · cases h
  | claimRewards i =>
    simp only [step] at h
    split at h
    · rename_i m hm
      simp only [Option.map_eq_some'] at h
      obtain ⟨s1, h1, rfl⟩ := h
      exact put_cov C hm h1 _
    · cases h
  | withdrawBond i =>
    simp only [step] at h
    split at h
    · rename_i m hm
      split at h
      · rename_i hs
        simp only [Option.some.injEq] at h; subst h
        have e := sumF_set (owedOf s.acc) s.ms i m { m with bond := 0, status := .closed } hm
        have e1 : owedOf s.acc m = 0 := by simp [owedOf, hs]
        have e2 : owedOf s.acc { m with bond := 0, status := .closed } = 0 := by simp [owedOf]
        unfold Cov at *
        simp only [credit] at *
        omega
      · cases h
    · cases h
  | withdrawCredit who =>
    simp only [step, Option.some.injEq] at h; subst h; exact C
  | slash i prover treasury =>
    simp only [step] at h
    split at h
    · rename_i m hm
      split at h
      · simp only [Option.bind_eq_some] at h
        obtain ⟨s1, h1, h⟩ := h
        obtain ⟨G1, hms, hacc, -, -⟩ := harvest_inv G h1
        obtain ⟨-, -, k⟩ := harvest_cov' C hm h1
        have hm1 := hm
        rw [← hms] at hm1
        apply distribute_cov' _ _ h
        · unfold Cov
          simp only [credit, tot]
          apply k
          simp [owedOf]
        · have p2 := sumF_set actOf s1.ms i m { m with bond := 0, status := .slashed, debt := 0 } hm1
          have g2 := sumF_ge actOf s1.ms i m hm1
          have e1 : actOf { m with bond := 0, status := .slashed, debt := 0 } = 0 := by simp [actOf]
          have := G1.active
          simp only [credit, tot]
          omega
      · cases h
    · cases h
  | forfeit losers winners treasury =>
    simp only [step, Option.bind_eq_some] at h
    obtain ⟨⟨s1, t⟩, h1, h⟩ := h
    have C1 := takeAll_cov losers s s1 t C h1
    have G1 := takeAll_inv losers s s1 0 t G h1
    simp only at h
    split at h
    · cases h; exact C1
    · apply distribute_cov' _ _ h
      · obtain ⟨e1, e2, e3, -⟩ := creditAll_fields
          (if winners = [] then 0 else t / winners.length) winners s1
        unfold Cov; rw [e1, e2, e3]; exact C1
      · obtain ⟨e1, -, -, e4⟩ := creditAll_fields
          (if winners = [] then 0 else t / winners.length) winners s1
        rw [e1, e4]; exact G1.active

theorem init_cov : Cov init := by simp [Cov, init, sumF]

/-- **Coverage over every run.** -/
theorem bond_cov : ∀ (ops : List Op) (s : St), Good s → Cov s → ∀ s', run s ops = some s' → Cov s'
  | [], s, _, C, s', h => by simp [run] at h; subst h; exact C
  | op :: ops, s, G, C, s', h => by
    simp only [run, Option.bind_eq_some] at h
    obtain ⟨s1, h1, h2⟩ := h
    exact bond_cov ops s1 (step_good G h1) (step_cov G C h1) s' h2

/-- **A reward claim never reverts** on a reachable state: the harvest is
    always within `reserved`. -/
theorem claim_ok (ops : List Op) (s : St) (hr : run init ops = some s) (i : Nat) (m : Mach)
    (hm : s.ms[i]? = some m) : ∃ s', step s (.claimRewards i) = some s' := by
  have C := bond_cov ops init init_good init_cov s hr
  obtain ⟨s1, h1, -⟩ := harvest_cov C hm
  exact ⟨put s1 i m, by simp [step, hm, h1]⟩

/-- **A slash never reverts** on a reachable state once its machine is
    active or exiting: its harvest and its distribution always go through. -/
theorem slash_ok (ops : List Op) (s : St) (hr : run init ops = some s) (i : Nat) (m : Mach)
    (hm : s.ms[i]? = some m) (hs : m.status = .active ∨ m.status = .exiting) (p t : Addr) :
    ∃ s', step s (.slash i p t) = some s' := by
  have C := bond_cov ops init init_good init_cov s hr
  obtain ⟨s1, h1, -⟩ := harvest_cov C hm
  simp only [step, hm, if_pos hs, h1, Option.some_bind]
  exact distribute_some _ _ _

/-- **A forfeit never reverts** on a reachable state. -/
theorem forfeit_ok (ops : List Op) (s : St) (hr : run init ops = some s)
    (losers : List (Nat × Nat)) (winners : List Addr) (t : Addr) :
    ∃ s', step s (.forfeit losers winners t) = some s' := by
  have C := bond_cov ops init init_good init_cov s hr
  obtain ⟨⟨s1, x⟩, h1⟩ := takeAll_some losers s C
  simp only [step, h1, Option.some_bind]
  split
  · exact ⟨_, rfl⟩
  · exact distribute_some _ _ _

end Formal.Nox.Bond

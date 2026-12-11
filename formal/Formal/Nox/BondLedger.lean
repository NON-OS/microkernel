/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The ledger of the machine bond (`Bond.lean`) holds over every run: the token
balance equals every bond plus every credit plus `reserved` plus
`undistributed`, and the three totals equal the sums they stand for. Inside
a call, `Inv s c` carries the `c` tokens taken from bonds and not yet
credited or set aside; every call starts and ends with none.
-/

import Formal.Nox.Bond

namespace Formal.Nox.Bond

theorem sumF_set (f : Mach → Nat) : ∀ (l : List Mach) (i : Nat) (m0 m : Mach),
    l[i]? = some m0 → sumF f (l.set i m) + f m0 = sumF f l + f m
  | [], _, _, _, h => by simp at h
  | x :: l, 0, m0, m, h => by
    simp at h; subst h; simp [sumF]; omega
  | x :: l, i + 1, m0, m, h => by
    simp at h; have := sumF_set f l i m0 m h; simp [sumF]; omega

theorem sumF_ge (f : Mach → Nat) : ∀ (l : List Mach) (i : Nat) (m0 : Mach),
    l[i]? = some m0 → f m0 ≤ sumF f l
  | [], _, _, h => by simp at h
  | x :: l, 0, m0, h => by simp at h; subst h; simp [sumF]
  | x :: l, i + 1, m0, h => by
    simp at h; have := sumF_ge f l i m0 h; simp [sumF]; omega

theorem sumF_append (f : Mach → Nat) : ∀ (l : List Mach) (m : Mach),
    sumF f (l ++ [m]) = sumF f l + f m
  | [], m => by simp [sumF]
  | x :: l, m => by simp [sumF, sumF_append f l m]; omega

theorem sumC_filter (who : Addr) : ∀ cs : List (Addr × Nat),
    sumC (cs.filter fun e => e.1 ≠ who) + creditOf who cs = sumC cs
  | [] => by simp [sumC, creditOf]
  | (a, v) :: cs => by
    have ih := sumC_filter who cs
    by_cases h : a = who
    · subst h; simp [sumC, creditOf] at ih ⊢; omega
    · simp [sumC, creditOf, h] at ih ⊢; omega

theorem credit_inv {s : St} {c : Nat} (a : Addr) (v : Nat) (h : Inv s (c + v)) :
    Inv (credit s a v) c :=
  ⟨by simp [credit]; have := h.bal; omega, h.bonded, h.active,
    by simp [credit, sumC]; have := h.credit; omega⟩

theorem harvest_inv {s s1 : St} {m : Mach} {c : Nat} (G : Inv s c) (h : harvest s m = some s1) :
    Inv s1 c ∧ s1.ms = s.ms ∧ s1.acc = s.acc ∧ s1.totalActive = s.totalActive ∧
      s1.totalBonded = s.totalBonded := by
  unfold harvest at h
  split at h
  · cases h
    refine ⟨credit_inv _ _ ⟨?_, G.bonded, G.active, G.credit⟩, rfl, rfl, rfl, rfl⟩
    have := G.bal; simp only; omega
  · cases h

theorem distribute_inv {s s' : St} {amt c : Nat} {t : Addr} (G : Inv s (c + amt))
    (h : distribute s amt t = some s') : Inv s' c := by
  unfold distribute at h
  split at h
  · cases h
    exact credit_inv _ _ ⟨by have := G.bal; simp only; omega, G.bonded, G.active, G.credit⟩
  · simp only at h
    split at h
    · cases h
      exact ⟨by have := G.bal; simp only; omega, G.bonded, G.active, G.credit⟩
    · cases h

theorem creditAll_inv (v : Nat) : ∀ (ws : List Addr) (s : St) (c : Nat),
    Inv s (c + v * ws.length) → Inv (creditAll s v ws) c
  | [], s, c, h => by simpa [creditAll] using h
  | w :: ws, s, c, h => by
    simp only [creditAll]
    apply creditAll_inv v ws
    apply credit_inv
    simp only [List.length_cons, Nat.mul_succ] at h
    rw [show c + v * ws.length + v = c + (v * ws.length + v) by omega]; exact h

theorem put_ms (s : St) (i : Nat) (m : Mach) :
    (put s i m).ms = s.ms.set i { m with debt := debtOf s.acc m } := rfl

theorem put_sums (s : St) (i : Nat) (m m0 : Mach) (hm : s.ms[i]? = some m0) :
    sumF (·.bond) (put s i m).ms + m0.bond = sumF (·.bond) s.ms + m.bond ∧
      sumF actOf (put s i m).ms + actOf m0 = sumF actOf s.ms + actOf m :=
  ⟨sumF_set _ _ _ _ _ hm, sumF_set _ _ _ _ _ hm⟩

/-- `_take` moves what it takes from the bonds into flight. -/
theorem take_inv {s s1 : St} {i w a c : Nat} (G : Inv s c) (h : take s i w = some (s1, a)) :
    Inv s1 (c + a) := by
  unfold take at h
  split at h
  · cases h; simpa using G
  · rename_i m hm
    split at h
    · simp only [Option.map_eq_some'] at h
      obtain ⟨s2, h2, he⟩ := h
      cases he
      obtain ⟨G2, hms, -, hta, htb⟩ := harvest_inv G h2
      rw [← hms] at hm
      have hp := put_sums s2 i { m with bond := m.bond - min w m.bond } m hm
      have hm1 : min w m.bond ≤ m.bond := Nat.min_le_right _ _
      have ha : actOf m ≤ m.bond := by unfold actOf; split <;> omega
      have ha' : actOf { m with bond := m.bond - min w m.bond } + min w m.bond ≥ actOf m := by
        by_cases hs : m.status = .active <;> simp [actOf, hs] <;> omega
      have ha'' : actOf { m with bond := m.bond - min w m.bond } ≤ actOf m := by
        by_cases hs : m.status = .active <;> simp [actOf, hs]
      have hge := sumF_ge actOf s2.ms i m hm
      have hgb := sumF_ge (·.bond) s2.ms i m hm
      simp only at hp
      have := G2.bal; have := G2.bonded; have := G2.active
      refine ⟨?_, ?_, ?_, G2.credit⟩ <;> simp only [tot] <;> simp only [put] at hp ⊢ <;> omega
    · cases h; simpa using G

theorem takeAll_inv : ∀ (ts : List (Nat × Nat)) (s s1 : St) (c t : Nat), Inv s c →
    takeAll s ts = some (s1, t) → Inv s1 (c + t)
  | [], s, s1, c, t, G, h => by simp [takeAll] at h; obtain ⟨rfl, rfl⟩ := h; simpa using G
  | (i, w) :: ts, s, s1, c, t, G, h => by
    simp only [takeAll, Option.bind_eq_some, Option.map_eq_some'] at h
    obtain ⟨⟨s2, a⟩, h2, ⟨s3, b⟩, h3, he⟩ := h
    simp only [Prod.mk.injEq] at he
    obtain ⟨rfl, rfl⟩ := he
    have := takeAll_inv ts s2 s3 (c + a) b (take_inv G h2) h3
    rwa [Nat.add_assoc] at this

theorem step_good {s s' : St} {op : Op} (G : Good s) (h : step s op = some s') : Good s' := by
  unfold Good at *
  have hb := G.bal; have hbo := G.bonded; have hac := G.active; have hcr := G.credit
  cases op with
  | register owner amt =>
    simp only [step, Option.some.injEq] at h; subst h
    refine ⟨?_, ?_, ?_, hcr⟩ <;> simp only [sumF_append] <;> simp [actOf] <;> omega
  | topUp i amt =>
    simp only [step] at h
    split at h
    · rename_i m hm
      split at h
      · rename_i hs
        simp only [Option.map_eq_some'] at h
        obtain ⟨s1, h1, rfl⟩ := h
        obtain ⟨G1, hms, -, -, -⟩ := harvest_inv G h1
        rw [← hms] at hm
        have hp := put_sums s1 i { m with bond := m.bond + amt } m hm
        have e : actOf { m with bond := m.bond + amt } = actOf m + amt := by simp [actOf, hs]
        have := G1.bal; have := G1.bonded; have := G1.active
        refine ⟨?_, ?_, ?_, G1.credit⟩ <;> simp only [tot, put] at hp ⊢ <;> omega
      · cases h
    · cases h
  | requestExit i =>
    simp only [step] at h
    split at h
    · rename_i m hm
      split at h
      · rename_i hs
        simp only [Option.map_eq_some'] at h
        obtain ⟨s1, h1, rfl⟩ := h
        obtain ⟨G1, hms, -, -, -⟩ := harvest_inv G h1
        rw [← hms] at hm
        have hp := put_sums s1 i { m with status := .exiting } m hm
        have e1 : actOf { m with status := .exiting } = 0 := by simp [actOf]
        have e2 : actOf m = m.bond := by simp [actOf, hs]
        have := G1.bal; have := G1.bonded; have := G1.active
        refine ⟨?_, ?_, ?_, G1.credit⟩ <;> simp only [put] at hp ⊢ <;> omega
      · cases h
    · cases h
  | withdrawBond i =>
    simp only [step] at h
    split at h
    · rename_i m hm
      split at h
      · rename_i hs
        simp only [Option.some.injEq] at h; subst h
        apply credit_inv (c := 0)
        have p1 := sumF_set (·.bond) s.ms i m { m with bond := 0, status := .closed } hm
        have p2 := sumF_set actOf s.ms i m { m with bond := 0, status := .closed } hm
        have g1 := sumF_ge (·.bond) s.ms i m hm
        have e1 : actOf { m with bond := 0, status := .closed } = 0 := by simp [actOf]
        have e2 : actOf m = 0 := by simp [actOf, hs]
        simp only at p1 p2 g1
        refine ⟨?_, ?_, ?_, hcr⟩ <;> simp only <;> omega
      · cases h
    · cases h
  | claimRewards i =>
    simp only [step] at h
    split at h
    · rename_i m hm
      simp only [Option.map_eq_some'] at h
      obtain ⟨s1, h1, rfl⟩ := h
      obtain ⟨G1, hms, -, -, -⟩ := harvest_inv G h1
      rw [← hms] at hm
      have hp := put_sums s1 i m m hm
      have := G1.bal; have := G1.bonded; have := G1.active
      refine ⟨?_, ?_, ?_, G1.credit⟩ <;> simp only [put] at hp ⊢ <;> omega
    · cases h
  | withdrawCredit who =>
    simp only [step, Option.some.injEq] at h; subst h
    have := sumC_filter who s.credits
    refine ⟨?_, hbo, hac, ?_⟩ <;> simp only <;> omega
  | slash i prover treasury =>
    simp only [step] at h
    split at h
    · rename_i m hm
      split at h
      · simp only [Option.bind_eq_some] at h
        obtain ⟨s1, h1, h⟩ := h
        obtain ⟨G1, hms, -, -, -⟩ := harvest_inv G h1
        rw [← hms] at hm
        apply distribute_inv (c := 0) _ h
        apply credit_inv
        have p1 := sumF_set (·.bond) s1.ms i m { m with bond := 0, status := .slashed, debt := 0 } hm
        have p2 := sumF_set actOf s1.ms i m { m with bond := 0, status := .slashed, debt := 0 } hm
        have g1 := sumF_ge (·.bond) s1.ms i m hm
        have g2 := sumF_ge actOf s1.ms i m hm
        have e1 : actOf { m with bond := 0, status := .slashed, debt := 0 } = 0 := by simp [actOf]
        have h2 := Nat.div_le_self m.bond 2
        have := G1.bal; have := G1.bonded; have := G1.active
        simp only at p1 p2 g1
        refine ⟨?_, ?_, ?_, G1.credit⟩ <;> simp only [tot] <;> omega
      · cases h
    · cases h
  | forfeit losers winners treasury =>
    simp only [step, Option.bind_eq_some] at h
    obtain ⟨⟨s1, t⟩, h1, h⟩ := h
    have G1 := takeAll_inv losers s s1 0 t G h1
    simp only at h
    split at h
    · cases h; subst t; simpa using G1
    · have hle : (if winners = [] then 0 else t / winners.length) * winners.length ≤ t := by
        split
        · simp
        · exact Nat.div_mul_le_self t _
      apply distribute_inv (c := 0) _ h
      apply creditAll_inv
      rw [show 0 + (t - (if winners = [] then 0 else t / winners.length) * winners.length) +
        (if winners = [] then 0 else t / winners.length) * winners.length = 0 + t by omega]
      exact G1

/-- **The bond ledger.** Over every run from deployment, the token
    balance is every bond plus every credit plus `reserved` plus
    `undistributed`, and `totalBonded`, `totalActiveBond` and `totalCredit`
    are the sums they name. -/
theorem bond_ledger : ∀ (ops : List Op) (s : St), Good s → ∀ s', run s ops = some s' → Good s'
  | [], s, G, s', h => by simp [run] at h; subst h; exact G
  | op :: ops, s, G, s', h => by
    simp only [run, Option.bind_eq_some] at h
    obtain ⟨s1, h1, h2⟩ := h
    exact bond_ledger ops s1 (step_good G h1) s' h2

theorem init_good : Good init := ⟨rfl, rfl, rfl, rfl⟩

theorem bond_solvent (ops : List Op) (s : St) (h : run init ops = some s) :
    s.bal = s.totalBonded + s.totalCredit + s.reserved + s.undist ∧
      s.totalBonded = sumF (·.bond) s.ms ∧ s.totalCredit = sumC s.credits := by
  have G := bond_ledger ops init init_good s h
  exact ⟨by simpa using G.bal, G.bonded, G.credit⟩

end Formal.Nox.Bond

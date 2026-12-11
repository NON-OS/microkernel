/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The escrow invariant and its preservation by every call: the order ids
are distinct and name exactly the stored orders, and the ledger held funds
are exactly the open orders' amounts.
-/

import Formal.Nox.Escrow

namespace Formal.Nox.Escrow

open Formal.Nox

/-- What an order still holds: its amount while funded, delivered or disputed. -/
def openAmt : Option Order → Nat
  | some o =>
    match o.status with
    | .funded => o.amount
    | .delivered _ => o.amount
    | .disputed => o.amount
    | _ => 0
  | none => 0

/-- Everything the open orders hold. -/
def heldBy (e : Esc) : Nat := (e.ids.map (fun id => openAmt (e.orders id))).sum

/-- The invariant of the escrow. -/
def Inv (e : Esc) : Prop :=
  e.ids.Nodup ∧ (∀ id, (e.orders id).isSome = true ↔ id ∈ e.ids) ∧ e.led.held = heldBy e

theorem sum_set (ids : List Nat) (hnd : ids.Nodup) (f g : Nat → Nat) (q : Nat) (hq : q ∈ ids)
    (h : ∀ p, p ≠ q → g p = f p) :
    (ids.map g).sum + f q = (ids.map f).sum + g q := by
  induction ids with
  | nil => cases hq
  | cons p ps ih =>
    rw [List.nodup_cons] at hnd
    simp only [List.map_cons, List.sum_cons]
    by_cases hp : p = q
    · subst hp
      have : ps.map g = ps.map f := List.map_congr_left fun x hx => h x (fun e => hnd.1 (e ▸ hx))
      rw [this]; omega
    · have hq' : q ∈ ps := by
        rcases List.mem_cons.1 hq with e | e
        · exact absurd e.symm hp
        · exact e
      have := ih hnd.2 hq'
      rw [h p hp]; omega

theorem openAmt_le (e : Esc) (hnd : e.ids.Nodup) (id : Nat) (hid : id ∈ e.ids) :
    openAmt (e.orders id) ≤ heldBy e := by
  unfold heldBy
  have := sum_set e.ids hnd (fun i => openAmt (e.orders i)) (fun i => if i = id then 0 else openAmt (e.orders i))
    id hid (fun p hp => by simp [hp])
  simp only [if_true] at this
  omega

/-- A ledger move that settles or refunds `a` leaves held funds `a` lower. -/
theorem led_held {P : Params} {t : Nat} {c : Addr} {L L' : Ledger} {k : Formal.Nox.Call}
    (h : Formal.Nox.step P t c L k = some L') :
    (∀ a payee, k = .settle a payee → a ≤ L.held ∧ L'.held = L.held - a) ∧
    (∀ a to, k = .refund a to → a ≤ L.held ∧ L'.held = L.held - a) ∧
    (k = .withdraw → L'.held = L.held) := by
  refine ⟨fun a payee hk => ?_, fun a to hk => ?_, fun hk => ?_⟩ <;> subst hk <;>
    simp only [Formal.Nox.step] at h
  · split at h
    · rename_i ha; cases h; exact ⟨ha, rfl⟩
    · cases h
  · split at h
    · rename_i ha; cases h; exact ⟨ha, rfl⟩
    · cases h
  · cases h; rfl

theorem setO_isSome (f : Nat → Option Order) (id : Nat) (o : Order) (j : Nat) :
    (setO f id o j).isSome = (if j = id then true else (f j).isSome) := by
  unfold setO; split <;> rfl

/-- **Closing an open order through the ledger** (release, refund, dispute)
    keeps the invariant: the ledger held funds and the open orders both
    fall by the amount of the order. -/
theorem move_inv {P : Params} {t : Nat} {c : Addr} {e e' : Esc} {id : Nat} {o : Order}
    {st : Status} {k : Formal.Nox.Call} (I : Inv e) (ho : e.orders id = some o)
    (hopen : openAmt (some o) = o.amount) (hst : st = .released ∨ st = .refunded)
    (hheld : ∀ L', Formal.Nox.step P t c e.led k = some L' → L'.held = e.led.held - o.amount)
    (h : move P t c e id o st k = some e') : Inv e' := by
  obtain ⟨hnd, hmem, hh⟩ := I
  unfold move at h
  cases eL : Formal.Nox.step P t c e.led k with
  | none => rw [eL] at h; cases h
  | some L =>
    rw [eL] at h; simp only [Option.map_some'] at h; cases h
    have hid : id ∈ e.ids := (hmem id).1 (by rw [ho]; rfl)
    refine ⟨hnd, fun j => ?_, ?_⟩
    · show (setO e.orders id _ j).isSome = true ↔ _
      rw [setO_isSome]; split
      · rename_i hj; subst hj; simp [hid]
      · exact hmem j
    · show L.held = (e.ids.map (fun i => openAmt (setO e.orders id { o with status := st } i))).sum
      rw [hheld L eL, hh]
      have hz : openAmt (setO e.orders id { o with status := st } id) = 0 := by
        unfold setO; rcases hst with rfl | rfl <;> simp [openAmt]
      have := sum_set e.ids hnd (fun i => openAmt (e.orders i))
        (fun i => openAmt (setO e.orders id { o with status := st } i)) id hid
        (fun p hp => by simp [setO, hp])
      simp only [hz, ho, hopen] at this
      unfold heldBy; omega

/-- An order relabelled in place, holding what it held, the ledger
    untouched. -/
theorem relabel_inv {e : Esc} {id : Nat} {o o' : Order} (I : Inv e) (ho : e.orders id = some o)
    (he : openAmt (some o') = openAmt (some o)) :
    Inv { e with orders := setO e.orders id o' } := by
  obtain ⟨hnd, hmem, hh⟩ := I
  have hid : id ∈ e.ids := (hmem id).1 (by rw [ho]; rfl)
  refine ⟨hnd, fun j => ?_, ?_⟩
  · show (setO e.orders id o' j).isSome = true ↔ j ∈ e.ids
    rw [setO_isSome]; split
    · rename_i hj; subst hj; simp [hid]
    · exact hmem j
  · show e.led.held = (e.ids.map (fun i => openAmt (setO e.orders id o' i))).sum
    rw [hh]; unfold heldBy
    congr 1
    apply List.map_congr_left
    intro x _
    by_cases hx : x = id
    · subst hx; simp only [setO, if_true]; rw [he, ho]
    · simp [setO, hx]

/-- **Every call keeps the invariant.** -/
theorem step_inv {P : Params} {t : Nat} {c : Addr} {e e' : Esc} {k : Call} (I : Inv e)
    (h : step P t c e k = some e') : Inv e' := by
  cases k with
  | fund id amount deadline payee refundTo =>
    obtain ⟨hnd, hmem, hh⟩ := I
    simp only [step] at h
    split at h
    · rename_i hc
      cases eL : Formal.Nox.step P t c e.led (.hold amount) with
      | none => rw [eL] at h; cases h
      | some L =>
        rw [eL] at h; simp only [Option.map_some'] at h; cases h
        have hnot : id ∉ e.ids := fun m => by
          have := (hmem id).2 m; rw [Option.isNone_iff_eq_none.mp hc.1] at this; cases this
        have hL : L.held = e.led.held + amount := by
          simp only [Formal.Nox.step] at eL; split at eL
          · cases eL; rfl
          · cases eL
        refine ⟨List.nodup_cons.2 ⟨hnot, hnd⟩, fun j => ?_, ?_⟩
        · show (setO e.orders id _ j).isSome = true ↔ j ∈ id :: e.ids
          rw [setO_isSome, List.mem_cons]; split
          · rename_i hj; simp [hj]
          · rename_i hj; simp [hj, hmem j]
        · show L.held = ((id :: e.ids).map (fun i => openAmt (setO e.orders id _ i))).sum
          rw [hL, hh]
          simp only [List.map_cons, List.sum_cons]
          have : e.ids.map (fun i => openAmt (setO e.orders id ⟨amount, payee, refundTo, t, deadline, .funded⟩ i)) =
              e.ids.map (fun i => openAmt (e.orders i)) :=
            List.map_congr_left fun x hx => by simp [setO, show x ≠ id from fun e' => hnot (e' ▸ hx)]
          rw [this]; simp [setO, openAmt, heldBy]; omega
    · cases h
  | deliver id =>
    obtain ⟨hnd, hmem, hh⟩ := I
    simp only [step] at h
    split at h
    · rename_i o ho
      split at h
      · rename_i hc
        cases h
        have hid : id ∈ e.ids := (hmem id).1 (by rw [ho]; rfl)
        refine ⟨hnd, fun j => ?_, ?_⟩
        · show (setO e.orders id _ j).isSome = true ↔ _
          rw [setO_isSome]; split
          · rename_i hj; subst hj; simp [hid]
          · exact hmem j
        · show e.led.held = (e.ids.map (fun i => openAmt (setO e.orders id _ i))).sum
          rw [hh]; unfold heldBy
          congr 1
          apply List.map_congr_left
          intro x _
          by_cases hx : x = id
          · subst hx; simp [setO, ho, openAmt, hc.1]
          · simp [setO, hx]
      · cases h
    · cases h
  | release id =>
    simp only [step] at h
    split at h
    · rename_i o ho
      split at h
      · rename_i d hd
        split at h
        · exact move_inv I ho (by simp [openAmt, hd]) (Or.inl rfl)
            (fun L' eL' => ((led_held eL').1 _ _ rfl).2) h
        · cases h
      · cases h
    · cases h
  | refund id =>
    simp only [step] at h
    split at h
    · rename_i o ho
      split at h
      · rename_i hc
        exact move_inv I ho (by rcases hc with ⟨h1, -⟩ | h1 <;> simp [openAmt, h1]) (Or.inr rfl)
          (fun L' eL' => ((led_held eL').2.1 _ _ rfl).2) h
      · cases h
    · cases h
  | dispute id valid =>
    simp only [step] at h
    split at h
    · rename_i o ho
      split at h
      · rename_i d hd
        split at h
        · cases h
          exact relabel_inv I ho (by simp [openAmt, hd])
        · cases h
      · cases h
    · cases h
  | withdraw =>
    obtain ⟨hnd, hmem, hh⟩ := I
    simp only [step] at h
    cases eL : Formal.Nox.step P t c e.led .withdraw with
    | none => rw [eL] at h; cases h
    | some L =>
      rw [eL] at h; simp only [Option.map_some'] at h; cases h
      exact ⟨hnd, hmem, by show L.held = _; rw [(led_held eL).2.2 rfl, hh]; rfl⟩

/-- **Every call keeps the ledger solvent.** -/
theorem step_solv {P : Params} {t : Nat} {c : Addr} {e e' : Esc} {k : Call}
    (hs : Solvent e.led) (h : step P t c e k = some e') : Solvent e'.led := by
  have viaMove : ∀ {id o st kk}, move P t c e id o st kk = some e' → Solvent e'.led := by
    intro id o st kk hm
    unfold move at hm
    cases eL : Formal.Nox.step P t c e.led kk with
    | none => rw [eL] at hm; cases hm
    | some L => rw [eL] at hm; simp only [Option.map_some'] at hm; cases hm; exact step_solvent hs eL
  cases k with
  | fund id amount deadline payee refundTo =>
    simp only [step] at h
    split at h
    · cases eL : Formal.Nox.step P t c e.led (.hold amount) with
      | none => rw [eL] at h; cases h
      | some L => rw [eL] at h; simp only [Option.map_some'] at h; cases h; exact step_solvent hs eL
    · cases h
  | deliver id =>
    simp only [step] at h
    split at h
    · split at h
      · cases h; exact hs
      · cases h
    · cases h
  | release id =>
    simp only [step] at h
    split at h
    · split at h
      · split at h
        · exact viaMove h
        · cases h
      · cases h
    · cases h
  | refund id =>
    simp only [step] at h
    split at h
    · split at h
      · exact viaMove h
      · cases h
    · cases h
  | dispute id valid =>
    simp only [step] at h
    split at h
    · split at h
      · split at h
        · cases h; exact hs
        · cases h
      · cases h
    · cases h
  | withdraw =>
    simp only [step] at h
    cases eL : Formal.Nox.step P t c e.led .withdraw with
    | none => rw [eL] at h; cases h
    | some L => rw [eL] at h; simp only [Option.map_some'] at h; cases h; exact step_solvent hs eL

end Formal.Nox.Escrow

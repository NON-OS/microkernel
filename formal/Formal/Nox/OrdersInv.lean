/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

How the ledger moves of `Formal.Nox.Orders` change what is held and keep
the ledger solvent, the payout of the jury included.
-/

import Formal.Nox.Orders
import Formal.Nox.EscrowInv

namespace Formal.Nox.Orders

open Formal.Nox

theorem held_hold {P : Params} {t : Nat} {c : Addr} {L L' : Ledger} {a : Nat}
    (h : Formal.Nox.step P t c L (.hold a) = some L') : L'.held = L.held + a := by
  simp only [Formal.Nox.step] at h
  split at h
  · cases h; rfl
  · cases h

theorem moves_cons {I : Imm} {t : Nat} {c : Addr} {k : Formal.Nox.Call} {ks : List Formal.Nox.Call}
    {L L' : Ledger} (h : moves I t c (k :: ks) L = some L') :
    ∃ M, Formal.Nox.step I.P t c L k = some M ∧ moves I t c ks M = some L' := by
  simp only [moves] at h
  cases e : Formal.Nox.step I.P t c L k with
  | none => rw [e] at h; cases h
  | some M => rw [e] at h; exact ⟨M, rfl, h⟩

theorem moves_nil {I : Imm} {t : Nat} {c : Addr} {L L' : Ledger} (h : moves I t c [] L = some L') :
    L' = L := (Option.some.inj h).symm

theorem moves_solvent {I : Imm} {t : Nat} {c : Addr} :
    ∀ {ks : List Formal.Nox.Call} {L L' : Ledger}, Solvent L → moves I t c ks L = some L' →
      Solvent L'
  | [], _, _, hs, h => by rw [moves_nil h]; exact hs
  | _ :: _, _, _, hs, h => by
    obtain ⟨M, e, r⟩ := moves_cons h
    exact moves_solvent (step_solvent hs e) r

theorem creditAll_le (ws : List Addr) (v : Nat) :
    ∀ (f : Addr → Nat) (L : List Addr), L.Nodup → sumOn (creditAll f ws v) L ≤ sumOn f L + ws.length * v := by
  induction ws with
  | nil => intro f L _; simp [creditAll]
  | cons w ws ih =>
    intro f L hL
    have a := ih (bump f w v) L hL
    have b := sumOn_bump f w v L hL
    simp only [creditAll, List.length_cons, Nat.succ_mul]
    omega

theorem share_le (fee n : Nat) :
    (if n = 0 then 0 else fee / n) * n ≤ fee := by
  split
  · simp
  · exact Nat.div_mul_le_self fee n

/-- The payout of the jury keeps the ledger solvent and takes the fee from what is
    held. -/
theorem payJury_ok {team : Addr} {fee : Nat} {ws : List Addr} {L L' : Ledger}
    (hs : Solvent L) (h : payJury team fee ws L = some L') :
    Solvent L' ∧ L'.held + fee = L.held := by
  unfold payJury at h
  split at h
  · rename_i hle
    cases h
    refine ⟨fun Ls hL => ?_, by simp only; omega⟩
    have base := hs Ls hL
    have s1 := sumOn_bump (creditAll L.credit ws (if ws.length = 0 then 0 else fee / ws.length)) team
      (fee - (if ws.length = 0 then 0 else fee / ws.length) * ws.length) Ls hL
    have s2 := creditAll_le ws (if ws.length = 0 then 0 else fee / ws.length) L.credit Ls hL
    have s3 := share_le fee ws.length
    rw [Nat.mul_comm] at s2
    simp only
    omega
  · cases h

/-- What an order still holds. -/
def openAmt : Option Order → Nat
  | some o =>
    match o.state with
    | .held => o.price
    | .contested => o.price + o.fee
    | _ => 0
  | none => 0

def heldBy (b : Book) : Nat := (b.ids.map (fun id => openAmt (b.orders id))).sum

def Inv (b : Book) : Prop :=
  b.ids.Nodup ∧ (∀ id, (b.orders id).isSome = true ↔ id ∈ b.ids) ∧ b.led.held = heldBy b

theorem setO_isSome (f : Nat → Option Order) (id : Nat) (o : Order) (j : Nat) :
    (setO f id o j).isSome = (if j = id then true else (f j).isSome) := by
  unfold setO; split <;> rfl

/-- A placed order: held grows by what the new order holds. -/
theorem place_inv {b : Book} {id : Nat} {o : Order} {L : Ledger} (I : Inv b)
    (hnone : (b.orders id).isNone = true) (hL : L.held = b.led.held + openAmt (some o)) :
    Inv (place b id o L) := by
  obtain ⟨hnd, hmem, hh⟩ := I
  have hnot : id ∉ b.ids := fun m => by
    have := (hmem id).2 m; rw [Option.isNone_iff_eq_none.mp hnone] at this; cases this
  refine ⟨List.nodup_cons.2 ⟨hnot, hnd⟩, fun j => ?_, ?_⟩
  · show (setO b.orders id o j).isSome = true ↔ j ∈ id :: b.ids
    rw [setO_isSome, List.mem_cons]; split
    · rename_i hj; simp [hj]
    · rename_i hj; simp [hj, hmem j]
  · show L.held = ((id :: b.ids).map (fun i => openAmt (setO b.orders id o i))).sum
    simp only [List.map_cons, List.sum_cons]
    have : b.ids.map (fun i => openAmt (setO b.orders id o i)) = b.ids.map (fun i => openAmt (b.orders i)) :=
      List.map_congr_left fun x hx => by simp [setO, show x ≠ id from fun e => hnot (e ▸ hx)]
    rw [this, hL, hh]; simp [setO, heldBy]; omega

/-- An order changed in place: held moves by the difference of what the two
    hold. -/
theorem put_inv {b : Book} {id : Nat} {o o' : Order} {L : Ledger} (I : Inv b)
    (ho : b.orders id = some o) (hL : L.held + openAmt (some o) = b.led.held + openAmt (some o')) :
    Inv (put b id o' L) := by
  obtain ⟨hnd, hmem, hh⟩ := I
  have hid : id ∈ b.ids := (hmem id).1 (by rw [ho]; rfl)
  refine ⟨hnd, fun j => ?_, ?_⟩
  · show (setO b.orders id o' j).isSome = true ↔ j ∈ b.ids
    rw [setO_isSome]; split
    · rename_i hj; subst hj; simp [hid]
    · exact hmem j
  · show L.held = (b.ids.map (fun i => openAmt (setO b.orders id o' i))).sum
    have := Formal.Nox.Escrow.sum_set b.ids hnd (fun i => openAmt (b.orders i))
      (fun i => openAmt (setO b.orders id o' i)) id hid (fun p hp => by simp [setO, hp])
    have hg : setO b.orders id o' id = some o' := by simp [setO]
    simp only [] at this
    rw [hg, ho] at this
    unfold heldBy at hh
    omega

end Formal.Nox.Orders

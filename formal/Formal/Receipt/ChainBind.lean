/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Truncation and binding of the receipt chain (F-17): split_cut
(Chain/Prefix.lean), chain_binds and a_receipt_frames, as listed in
ChainRules.lean.
-/
import Formal.Receipt.Chain.Prefix

namespace Formal.Receipt

variable (H : Bytes → Bytes)

/-- No collision, and 32-byte outputs: BLAKE3, idealized. -/
def NoCollision : Prop := (∀ x, (H x).length = 32) ∧ ∀ x y, H x = H y → x = y

theorem step_inj {H : Bytes → Bytes} (cr : NoCollision H) {p q h h' b b' : Bytes} (lp : p.length = 32) (lq : q.length = 32)
    (lh : h.length = 8) (lh' : h'.length = 8) (e : step H p h b = step H q h' b') : p = q ∧ h = h' ∧ b = b' := by
  have e1 := cr.2 _ _ e
  simp only [List.append_assoc] at e1
  have e2 := List.append_cancel_left e1
  obtain ⟨pq, e3⟩ := List.append_inj e2 (by rw [lp, lq])
  obtain ⟨hh, bb⟩ := List.append_inj e3 (by rw [lh, lh'])
  exact ⟨pq, hh, bb⟩

def Heads8 (ls : List (Bytes × Bytes)) : Prop := ∀ x ∈ ls, x.1.length = 8

theorem chainFrom_binds {H : Bytes → Bytes} (cr : NoCollision H) : ∀ (i : Nat) (p q : Bytes) (ls ms : List (Bytes × Bytes)) (x : Bytes),
    p.length = 32 → q.length = 32 → Heads8 ls → Heads8 ms →
    (chainFrom H p ls)[i]? = some x → (chainFrom H q ms)[i]? = some x → p = q ∧ ls.take i = ms.take i
  | 0, p, q, ls, ms, x, _, _, _, _, a, b => by
    cases ls <;> cases ms <;> simp [chainFrom] at a b <;> subst_vars <;> simp
  | i + 1, p, q, [], ms, x, _, _, _, _, a, _ => by simp [chainFrom] at a
  | i + 1, p, q, _ :: _, [], x, _, _, _, _, _, b => by simp [chainFrom] at b
  | i + 1, p, q, (h, b) :: ls, (h', b') :: ms, x, lp, lq, hl, hm, ea, eb => by
    simp only [chainFrom, List.getElem?_cons_succ] at ea eb
    have ih := chainFrom_binds cr i _ _ ls ms x (cr.1 _) (cr.1 _) (fun y hy => hl y (by simp [hy]))
      (fun y hy => hm y (by simp [hy])) ea eb
    obtain ⟨pq, hh, bb⟩ := step_inj cr lp lq (hl (h, b) (by simp)) (hm (h', b') (by simp))
      (show step H p h b = step H q h' b' from ih.1)
    subst pq hh bb
    exact ⟨rfl, by simp [ih.2]⟩

theorem heads8 : ∀ {ks : List Nat} {ls : List (Bytes × Bytes)}, LinksOk ks ls → Heads8 ls
  | [], [], _ => by simp [Heads8]
  | _ :: _, (h, b) :: ls, ⟨o1, o2⟩ => by
    intro y hy; simp at hy; rcases hy with rfl | hy
    · exact o1.1
    · exact heads8 o2 y hy
  | [], _ :: _, o => o.elim
  | _ :: _, [], o => o.elim

/-- **Binding.** Two framed receipts with the same Li have the same header
and the same links 1 to i. -/
theorem chain_binds {H : Bytes → Bytes} (cr : NoCollision H) {a b : Bytes} {f g : Frame} (ea : split a = some f)
    (eb : split b = some g) {i : Nat} {x : Bytes} (hf : (chainOf H f)[i]? = some x) (hg : (chainOf H g)[i]? = some x) :
    f.header = g.header ∧ f.links.take i = g.links.take i := by
  obtain ⟨_, lf, _, okf, _⟩ := split_shape ea
  obtain ⟨_, lg, _, okg, _⟩ := split_shape eb
  obtain ⟨e0, et⟩ := chainFrom_binds cr i _ _ _ _ x (cr.1 _) (cr.1 _) (heads8 okf) (heads8 okg) hf hg
  have := cr.2 _ _ e0
  exact ⟨List.append_cancel_left this, et⟩

/-- Not empty: a header and seven empty links frame, and the chain has L0 to L7. -/
theorem a_receipt_frames :
    (split (MAGIC ++ [1, 0, 7, 0, 0, 0, 0, 0] ++
      ([1, 2, 3, 4, 5, 6, 7].map (fun k => [k, 0, 0, 0, 0, 0, 0, 0])).flatten)).map
      (fun f => ((chainOf id f).length, f.rest)) = some (8, []) := by
  decide

end Formal.Receipt

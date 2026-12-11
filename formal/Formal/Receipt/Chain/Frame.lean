/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Framing lemmas of the receipt reader (Chain.lean): `take` cuts exactly n
bytes, one link frames exactly as `LinkOk` says, and a run of links frames
exactly as `LinksOk` says, in both directions.
-/
import Formal.Receipt.Chain

namespace Formal.Receipt

theorem take_spec {n : Nat} {bs x r : Bytes} (h : take n bs = some (x, r)) : bs = x ++ r ∧ x.length = n := by
  unfold take at h
  split at h
  · rename_i hn; cases h; exact ⟨(List.take_append_drop n bs).symm, by simp; omega⟩
  · contradiction

theorem take_app {x r : Bytes} : take x.length (x ++ r) = some (x, r) := by
  simp [take]

/-- What one framed link is. -/
def LinkOk (k : Nat) (h b : Bytes) : Prop :=
  h.length = 8 ∧ le16 h 0 = k ∧ le16 h 2 = 0 ∧ le32 h 4 ≤ MAX_BODY ∧ b.length = le32 h 4

theorem link_spec {k : Nat} {bs h b r : Bytes} (e : link k bs = some (h, b, r)) : bs = h ++ b ++ r ∧ LinkOk k h b := by
  unfold link at e
  split at e
  · contradiction
  · rename_i head r0 ht
    split at e
    · contradiction
    · rename_i hc
      split at e
      · contradiction
      · rename_i body r1 hb
        cases e
        obtain ⟨e1, l1⟩ := take_spec ht
        obtain ⟨e2, l2⟩ := take_spec hb
        simp at hc
        refine ⟨by rw [e1, e2]; simp, l1, by omega, by omega, by omega, l2⟩

theorem link_of {k : Nat} {h b : Bytes} (ok : LinkOk k h b) (r : Bytes) : link k (h ++ b ++ r) = some (h, b, r) := by
  obtain ⟨l8, kk, z, mx, lb⟩ := ok
  unfold link
  rw [List.append_assoc, ← l8, take_app]
  have c : (le16 h 0 != k || le16 h 2 != 0 || decide (MAX_BODY < le32 h 4)) = false := by
    simp [kk, z]; omega
  simp only [c, Bool.false_eq_true, if_false]
  rw [← lb, take_app]

def LinksOk : List Nat → List (Bytes × Bytes) → Prop
  | [], [] => True
  | k :: ks, (h, b) :: ls => LinkOk k h b ∧ LinksOk ks ls
  | _, _ => False

theorem links_spec : ∀ {ks : List Nat} {bs : Bytes} {ls : List (Bytes × Bytes)} {rest : Bytes},
    links ks bs = some (ls, rest) → bs = linkBytes ls ++ rest ∧ LinksOk ks ls
  | [], bs, ls, rest, e => by simp [links] at e; obtain ⟨rfl, rfl⟩ := e; exact ⟨rfl, trivial⟩
  | k :: ks, bs, ls, rest, e => by
    unfold links at e
    split at e
    · contradiction
    · rename_i h b r hl
      split at e
      · contradiction
      · rename_i ls' rest' hr
        cases e
        obtain ⟨e1, ok1⟩ := link_spec hl
        obtain ⟨e2, ok2⟩ := links_spec hr
        exact ⟨by rw [e1, e2]; simp [linkBytes], ok1, ok2⟩

theorem links_of : ∀ {ks : List Nat} {ls : List (Bytes × Bytes)}, LinksOk ks ls → ∀ t, links ks (linkBytes ls ++ t) = some (ls, t)
  | [], [], _, t => by simp [links, linkBytes]
  | k :: ks, (h, b) :: ls, ⟨o1, o2⟩, t => by
    unfold links
    rw [show linkBytes ((h, b) :: ls) ++ t = h ++ b ++ (linkBytes ls ++ t) by simp [linkBytes],
      link_of o1]
    simp only [links_of o2 t]
  | [], _ :: _, o, _ => o.elim
  | _ :: _, [], o, _ => o.elim

end Formal.Receipt

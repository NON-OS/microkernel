/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Prefixes of a framed receipt (ChainBind.lean): a prefix of the bytes either
does not frame a step or frames it the same way, so a receipt cut inside
its header or its seven links does not frame (split_cut).
-/
import Formal.Receipt.ChainRules

namespace Formal.Receipt

theorem take_pre {n : Nat} {bs x r p t : Bytes} (e : take n bs = some (x, r)) (hp : p ++ t = bs) :
    take n p = none ∨ ∃ r', take n p = some (x, r') ∧ r' ++ t = r := by
  obtain ⟨e1, l1⟩ := take_spec e
  subst l1; subst e1
  unfold take
  split
  · rename_i hn
    right
    refine ⟨p.drop x.length, ?_, ?_⟩
    · have := List.take_append_of_le_length (l₂ := t) hn
      rw [hp, List.take_left' rfl] at this
      rw [← this]
    · have := List.drop_append_of_le_length (l₂ := t) hn
      rw [hp, List.drop_left] at this
      exact this.symm
  · left; rfl

theorem link_pre {k : Nat} {bs h b r p t : Bytes} (e : link k bs = some (h, b, r)) (hp : p ++ t = bs) :
    link k p = none ∨ ∃ r', link k p = some (h, b, r') ∧ r' ++ t = r := by
  obtain ⟨e1, ok⟩ := link_spec e
  have t1 : take 8 bs = some (h, b ++ r) := by rw [e1, List.append_assoc, ← ok.1]; exact take_app
  rcases take_pre t1 hp with n1 | ⟨r1, h1, q1⟩
  · left; unfold link; rw [n1]
  · have t2 : take (le32 h 4) (b ++ r) = some (b, r) := by rw [← ok.2.2.2.2]; exact take_app
    rcases take_pre t2 q1 with n2 | ⟨r2, h2, q2⟩
    · left
      unfold link; rw [h1]
      have c : (le16 h 0 != k || le16 h 2 != 0 || decide (MAX_BODY < le32 h 4)) = false := by
        simp [ok.2.1, ok.2.2.1]; have := ok.2.2.2.1; omega
      simp only [c, Bool.false_eq_true, if_false, n2]
    · right
      refine ⟨r2, ?_, q2⟩
      unfold link; rw [h1]
      have c : (le16 h 0 != k || le16 h 2 != 0 || decide (MAX_BODY < le32 h 4)) = false := by
        simp [ok.2.1, ok.2.2.1]; have := ok.2.2.2.1; omega
      simp only [c, Bool.false_eq_true, if_false, h2]

theorem links_pre : ∀ {ks : List Nat} {bs p t rest : Bytes} {ls : List (Bytes × Bytes)},
    links ks bs = some (ls, rest) → p ++ t = bs →
      links ks p = none ∨ ∃ rest', links ks p = some (ls, rest') ∧ rest' ++ t = rest
  | [], bs, p, t, rest, ls, e, hp => by
    simp [links] at e; obtain ⟨rfl, rfl⟩ := e; right; exact ⟨p, by simp [links], hp⟩
  | k :: ks, bs, p, t, rest, ls, e, hp => by
    unfold links at e
    split at e
    · contradiction
    · rename_i h b r hl
      split at e
      · contradiction
      · rename_i ls' rest' hr
        cases e
        rcases link_pre hl hp with n1 | ⟨r1, h1, q1⟩
        · left; unfold links; rw [n1]
        · rcases links_pre hr q1 with n2 | ⟨r2, h2, q2⟩
          · left; unfold links; rw [h1]; simp only [n2]
          · right; refine ⟨r2, ?_, q2⟩; unfold links; rw [h1]; simp only [h2]

theorem split_cut {bs : Bytes} {f : Frame} (e : split bs = some f) {p t : Bytes}
    (hp : p ++ t = f.header ++ linkBytes f.links) (ht : t ≠ []) : split p = none := by
  have full := tail_free e []
  simp only [List.append_nil] at full
  obtain ⟨_, l16, hok, _, _⟩ := split_shape e
  have t1 : take 16 (f.header ++ linkBytes f.links) = some (f.header, linkBytes f.links) := by
    rw [← l16]; exact take_app
  rcases take_pre t1 hp with n1 | ⟨r1, h1, q1⟩
  · unfold split; rw [n1]
  · have hl : links KINDS (linkBytes f.links) = some (f.links, []) := by
      have := links_of (split_shape e).2.2.2.1 []
      simpa using this
    rcases links_pre hl q1 with n2 | ⟨r2, h2, q2⟩
    · unfold split; rw [h1]; simp only [hok, Bool.not_true, Bool.false_eq_true, if_false, n2]
    · exact absurd (List.append_eq_nil.mp q2).2 ht

end Formal.Receipt

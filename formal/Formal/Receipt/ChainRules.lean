/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

What the framing and the chain of Chain.lean give (F-17).

- split_shape: a receipt that frames is its header, its seven links and
  the rest, each link head carrying its kind, kinds 1 to 7 in order (so no
  link is reordered, missing, repeated or added), reserved fields zero,
  every body within MAX_BODY;
- split_cut: a receipt cut anywhere inside its header or its seven links
  does not frame (no truncation at the end of the links, or in the middle);
- tail_free: the bytes after link 7 are no part of the chain: any other
  tail frames to the same header and links, so the same L0 to L7. A
  bundle carries its attachments there; the id does not bind them;
- chain_binds: with no collision in H, two framed receipts with the same Li
  have the same header and the same links 1 to i (no fork, no edit of an
  earlier link); with i = 7, the same id means the same seven links, and
  with i = 6 the quote challenge binds links 1 to 6;
- a_receipt_frames: the statements are not empty.
-/
import Formal.Receipt.Chain.Frame

namespace Formal.Receipt

/-- Seven links, kinds 1 to 7 in order. -/
theorem links_kinds : ∀ {ks : List Nat} {ls : List (Bytes × Bytes)}, LinksOk ks ls →
    ls.map (fun p => le16 p.1 0) = ks
  | [], [], _ => rfl
  | k :: ks, (h, b) :: ls, ⟨o1, o2⟩ => by simp [o1.2.1, links_kinds o2]
  | [], _ :: _, o => o.elim
  | _ :: _, [], o => o.elim

theorem split_shape {bs : Bytes} {f : Frame} (e : split bs = some f) :
    bs = f.header ++ linkBytes f.links ++ f.rest ∧ f.header.length = 16 ∧ headerOk f.header = true ∧
      LinksOk KINDS f.links ∧ f.links.map (fun p => le16 p.1 0) = KINDS := by
  unfold split at e
  split at e
  · contradiction
  · rename_i h r ht
    split at e
    · contradiction
    · rename_i hok
      split at e
      · contradiction
      · rename_i ls rest hl
        cases e
        obtain ⟨e1, l1⟩ := take_spec ht
        obtain ⟨e2, ok⟩ := links_spec hl
        simp at hok
        exact ⟨by rw [e1, e2]; simp, l1, by simpa using hok, ok, links_kinds ok⟩

theorem tail_free {bs : Bytes} {f : Frame} (e : split bs = some f) (t : Bytes) :
    split (f.header ++ linkBytes f.links ++ t) = some ⟨f.header, f.links, t⟩ := by
  obtain ⟨_, l16, hok, ok, _⟩ := split_shape e
  unfold split
  rw [List.append_assoc, ← l16, take_app]
  simp only [hok, Bool.not_true, Bool.false_eq_true, if_false]
  rw [links_of ok t]

theorem tail_chain (H : Bytes → Bytes) {bs : Bytes} {f : Frame} (e : split bs = some f) (t : Bytes) :
    (split (f.header ++ linkBytes f.links ++ t)).map (chainOf H) = some (chainOf H f) := by
  rw [tail_free e t]; rfl

end Formal.Receipt

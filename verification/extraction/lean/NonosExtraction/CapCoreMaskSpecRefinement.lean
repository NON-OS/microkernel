/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**The mask change commutes with a Delete, in the specification.**
`deletePost_maskSetPost`: setting a process mask (`maskSetPost`) and then
deleting a slot is deleting it and then setting the mask: neither the
delete reads a mask nor the mask change a slot. `acts_deletePost` and
`acts_maskSetPost`: a process that acts keeps acting across either. These
let the kernel order of `core::mask::narrow` (mask first, then the
Deletes) be read in the order `Step.maskSet` needs (Deletes first).
-/

import NonosExtraction.CapCoreCloseLoopRefinement

open Formal.Cap

set_option linter.unusedSimpArgs false

namespace NonosExtraction.CapCoreMask

theorem mapCaps_maskSetPost (s : St) (p : Pid) (m : Formal.Caps) (f : Slot → Cap → Option Cap) :
    (maskSetPost s p m).mapCaps f = maskSetPost (s.mapCaps f) p m := by
  unfold maskSetPost St.mapCaps; simp only
  congr 1; funext q; by_cases hq : q = p
  · subst hq; simp only; cases s.procs q <;> rfl
  · simp only [if_neg hq]

theorem put_maskSetPost (s : St) (p : Pid) (m : Formal.Caps) (x : Slot) (v : Option Cap) :
    (maskSetPost s p m).put x v = maskSetPost (s.put x v) p m := by
  unfold maskSetPost St.put; simp only
  congr 1; funext q; by_cases hq : q = p
  · subst hq; simp only; cases s.procs q <;> rfl
  · simp only [if_neg hq]

theorem tick_maskSetPost (s : St) (p : Pid) (m : Formal.Caps) :
    (maskSetPost s p m).tick = maskSetPost s.tick p m := rfl

theorem cancelled_maskSetPost (a b : St) (p : Pid) (m : Formal.Caps) :
    cancelled (maskSetPost a p m) (maskSetPost b p m) = maskSetPost (cancelled a b) p m := by
  unfold cancelled
  have : cancelGone (maskSetPost b p m) a.ipc = cancelGone b a.ipc :=
    cancelGone_congr _ (fun y => lookup_maskSetPost b p m y)
  rw [ipc_maskSetPost, this]
  rfl

theorem deletePost_maskSetPost (s : St) (p : Pid) (m : Formal.Caps) (x : Slot) (k : Cap) :
    deletePost (maskSetPost s p m) x k = maskSetPost (deletePost s x k) p m := by
  unfold deletePost
  rw [mapCaps_maskSetPost, put_maskSetPost, cancelled_maskSetPost, tick_maskSetPost]

theorem acts_deletePost (s : St) (c : Pid) (x : Slot) (k : Cap) (ha : Acts s c) :
    Acts (deletePost s x k) c := by
  obtain ⟨hm, u, hu, hs⟩ := ha
  refine ⟨?_, u, ?_, ?_⟩
  · show ((s.mapCaps _).put x none).maskOf c ≠ none
    rw [St.maskOf_put, St.maskOf_mapCaps]; exact hm
  · show (cancelGone _ s.ipc).th u = _
    unfold cancelGone; simp only [hu]; rfl
  · exact hs

theorem acts_maskSetPost (s : St) (p c : Pid) (m : Formal.Caps) (ha : Acts s c) :
    Acts (maskSetPost s p m) c := by
  obtain ⟨hm, u, hu, hs⟩ := ha
  refine ⟨?_, u, hu, hs⟩
  rw [maskOf_maskSetPost]; split
  · cases e : s.maskOf c with
    | none => exact absurd e hm
    | some _ => simp
  · exact hm

end NonosExtraction.CapCoreMask

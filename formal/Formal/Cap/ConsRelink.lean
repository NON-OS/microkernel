/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

**Step consistency: move and delete.** Both rewrite the parent link of
every child of the slot they empty, in every table. The rewrite reads only
the link, so it commutes with dropping `born` (`reparent_unborn`) and the
slots of members stay alike (`reparent_view`); the threads blocked through
the emptied slot are woken alike (`cancel_view`).
-/

import Formal.Cap.ConsTab

namespace Formal.Cap

open St

theorem reparent_unborn (x : Slot) (np : Option Slot) (k : Cap) :
    (reparent x np k).unborn = reparent x np k.unborn := by
  by_cases h : k.parent = some x <;> simp [reparent, h, Cap.unborn]

theorem reparent_view {a b : Option Cap} (x : Slot) (np : Option Slot)
    (e : b.map Cap.unborn = a.map Cap.unborn) :
    (b.bind fun c => some (reparent x np c)).map Cap.unborn =
      (a.bind fun c => some (reparent x np c)).map Cap.unborn :=
  match a, b, e with
  | none, none, _ => rfl
  | some k, some k', e => by
    have e' := Option.some.inj e
    show some (reparent x np k').unborn = some (reparent x np k).unborn
    rw [reparent_unborn, reparent_unborn, e']
  | none, some _, e => by cases e
  | some _, none, e => by cases e

variable {P : Plat} {D : Pid → Prop} {s t : St}

theorem cons_move (B : Both P D s t) {c : Pid} {hs hd : Handle} {k k' : Cap} (hc : D c)
    (hk : s.lookup ⟨c, hs⟩ = some k) (hk' : t.lookup ⟨c, hs⟩ = some k')
    (hl : s.maskOf c ≠ none) (hl' : t.maskOf c ≠ none)
    (st : Step P s (movePost s ⟨c, hs⟩ ⟨c, hd⟩ k)) :
    View D (movePost s ⟨c, hs⟩ ⟨c, hd⟩ k) (movePost t ⟨c, hs⟩ ⟨c, hd⟩ k') := by
  have htab : ∀ q, D q → ∀ h, ((movePost t ⟨c, hs⟩ ⟨c, hd⟩ k').lookup ⟨q, h⟩).map Cap.unborn =
      ((movePost s ⟨c, hs⟩ ⟨c, hd⟩ k).lookup ⟨q, h⟩).map Cap.unborn := fun q hq h => by
    obtain ⟨k2, e2, e⟩ := unborn_some (B.view.table c hc hs) hk
    rw [hk'] at e2; cases e2
    rw [lookup_move hl' hl', lookup_move hl hl]
    split
    · exact congrArg some e
    · split
      · rfl
      · exact reparent_view _ _ (B.view.table q hq h)
  exact view_tab B.view (maskOf_move s _ _ _) (maskOf_move t _ _ _) rfl rfl rfl rfl rfl rfl rfl
    rfl rfl rfl htab (fun q hq hl => B.view.made q hq hl)
    (fun u hu => cancel_view B.view htab hu) (objs_kept B st rfl rfl rfl rfl rfl rfl rfl)

theorem cons_delete (B : Both P D s t) {c : Pid} {h : Handle} {k k' : Cap} (hc : D c)
    (hk : s.lookup ⟨c, h⟩ = some k) (hk' : t.lookup ⟨c, h⟩ = some k')
    (hl : s.maskOf c ≠ none) (hl' : t.maskOf c ≠ none)
    (st : Step P s (deletePost s ⟨c, h⟩ k)) :
    View D (deletePost s ⟨c, h⟩ k) (deletePost t ⟨c, h⟩ k') := by
  have htab : ∀ q, D q → ∀ h0, ((deletePost t ⟨c, h⟩ k').lookup ⟨q, h0⟩).map Cap.unborn =
      ((deletePost s ⟨c, h⟩ k).lookup ⟨q, h0⟩).map Cap.unborn := fun q hq h0 => by
    rw [lookup_delete hl', lookup_delete hl, (B.cap hc hk hk').2.2.2.2]
    split
    · rfl
    · exact reparent_view _ _ (B.view.table q hq h0)
  exact view_tab B.view (maskOf_delete s _ _) (maskOf_delete t _ _) rfl rfl rfl rfl rfl rfl rfl
    rfl rfl rfl htab (fun q hq hl => B.view.made q hq hl)
    (fun u hu => cancel_view B.view htab hu) (objs_kept B st rfl rfl rfl rfl rfl rfl rfl)

end Formal.Cap

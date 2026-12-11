/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Noninterference over runs, the frame half (F-7): whatever the processes
outside a separated set `D` do, in any number of steps, everything of `D`
stays as it was.

`OutRun P D s s'`: a run of steps from `s` to `s'`, each taken by a process
outside `D`.

`outside_run_kept`: from a reachable state where `D` is separated, such a
run keeps everything of `D` (`Kept`), and `D` is separated at its end. The
separation is asked of the first state only: `sep_step` carries it along.

Not here: that what a member of `D` does next depends on the part of `D`
alone (step consistency, the confidentiality half), and so the theorem that
purges the outsider steps of a run with member steps in it.
-/

import Formal.Cap.LocalRespect
import Formal.Cap.SepStep
import Formal.Cap.Mem

namespace Formal.Cap

open St

/-- An object of `D` stays one across any step from a separated state. -/
theorem own_step {P : Plat} {s s' : St} (J : IpcInv P s) (st : Step P s s') {D : Pid → Prop}
    (S : Sep s D) {o : ObjRef} (ho : Own s D o) : Own s' D o := by
  refine ⟨fun h => ho.1 (created_none_back st o h), fun p hp => ?_⟩
  obtain ⟨p0, h0, e⟩ := holder_side J st S ho.1 hp
  exact e.1 (ho.2 p0 h0)

/-- What is kept over two stretches is kept over both. -/
theorem kept_trans {D : Pid → Prop} {s s1 s2 : St} (h1 : Kept D s s1) (h2 : Kept D s1 s2)
    (ho : ∀ o, Own s D o → Own s1 D o) : Kept D s s2 := by
  have live : ∀ q, D q → s.maskOf q ≠ none → s1.maskOf q ≠ none :=
    fun q hq hl => by rw [h1.mask q hq hl]; exact hl
  have thr : ∀ t, Of s D t → Of s1 D t := fun t ht => by
    unfold Of; rw [h1.space t ht]; exact ⟨ht.1, live _ ht.1 ht.2⟩
  exact
    { table := fun q hq h => (h2.table q hq h).trans (h1.table q hq h)
      mask := fun q hq hl => (h2.mask q hq (live q hq hl)).trans (h1.mask q hq hl)
      maxLvl := fun q hq hl => (h2.maxLvl q hq (live q hq hl)).trans (h1.maxLvl q hq hl)
      made := fun q hq hl => (h2.made q hq (live q hq hl)).trans (h1.made q hq hl)
      th := fun t ht => (h2.th t (thr t ht)).trans (h1.th t ht)
      inbox := fun t ht => (h2.inbox t (thr t ht)).trans (h1.inbox t ht)
      replyTo := fun t ht => (h2.replyTo t (thr t ht)).trans (h1.replyTo t ht)
      got := fun t ht => (h2.got t (thr t ht)).trans (h1.got t ht)
      space := fun t ht => (h2.space t (thr t ht)).trans (h1.space t ht)
      notif := fun o h => (h2.notif o (ho o h)).trans (h1.notif o h)
      lvl := fun o h => (h2.lvl o (ho o h)).trans (h1.lvl o h)
      sealed := fun o h => (h2.sealed o (ho o h)).trans (h1.sealed o h)
      frames := fun o h => (h2.frames o (ho o h)).trans (h1.frames o h)
      maps := fun o h hm => (h2.maps o (ho o h) (fun va e he =>
        ho _ (hm va e (by rw [← h1.maps o h hm]; exact he)))).trans (h1.maps o h hm) }

/-- A run of steps, each taken by a process outside `D`. -/
inductive OutRun (P : Plat) (D : Pid → Prop) : St → St → Prop
  | refl (s : St) : OutRun P D s s
  | step {s s1 s2 : St} {a : Pid} {st : Step P s1 s2} :
      OutRun P D s s1 → StepBy st a → ¬ D a → OutRun P D s s2

/-- The invariants, the separation and the part of `D` along an outside run. -/
theorem outrun_all {P : Plat} {D : Pid → Prop} {s s' : St} (r : OutRun P D s s')
    (I : Inv P s) (J : IpcInv P s) (K : SpaceInv s) (S : Sep s D) :
    Inv P s' ∧ IpcInv P s' ∧ SpaceInv s' ∧ Sep s' D ∧ Kept D s s' ∧
      ∀ o, Own s D o → Own s' D o := by
  induction r with
  | refl => exact ⟨I, J, K, S, kept_refl D _, fun _ h => h⟩
  | @step s1 s2 a st _ hb ha ih =>
    obtain ⟨I1, J1, K1, S1, k1, o1⟩ := ih
    exact ⟨inv_step I1 st, ipcinv_step I1 J1 st, spaceinv_step K1 st, sep_step I1 J1 st S1,
      kept_trans k1 (local_respect I1 J1 K1 hb (apart_of_sep S1 ha)) o1,
      fun o h => own_step J1 st S1 (o1 o h)⟩

/-- **Outsiders cannot change a separated set.** From a reachable state where
    `D` is separated, a run of steps each taken by a process outside `D` keeps
    everything of `D`, and leaves `D` separated. -/
theorem outside_run_kept {P : Plat} {D : Pid → Prop} {s s' : St} (hr : Reachable P s)
    (S : Sep s D) (r : OutRun P D s s') : Kept D s s' ∧ Sep s' D :=
  have h := outrun_all r (inv_reachable hr) (ipcinv_reachable hr) (spaceinv_reachable hr) S
  ⟨h.2.2.2.2.1, h.2.2.2.1⟩

end Formal.Cap

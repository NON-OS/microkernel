/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The per-process object quota as a step of the model (proof-targets-spec F5).
`St.made` counts the endpoints and notifications each process made (the
kinds `core::quota` counts); `create` of one needs it below the limit of the
creator mask and adds one; `spawn` and `exit` reset the count of the pid, as
`core::quota::forget` does on open and close.

`made_bounded`: over every reachable state no process has made more than the
largest limit. The bound is not the limit of the current mask: a mask change
can drop RegisterService from a process holding 1,024 objects, which then
holds more than 64 and can make no more, as the kernel `room` checks at
each make; that per-make check is `create` premise.
-/

import Formal.Cap.Spec

namespace Formal.Cap

/-- What each step does to the counts: nothing, or `create` adds one to its
    creator below its limit, or `spawn` and `exit` zero one pid. -/
theorem made_of_step {P : Plat} {s s' : St} (st : Step P s s') :
    s'.made = s.made ∨
    (∃ c m, s.maskOf c = some m ∧ s.made c < P.limitOf m ∧
      s'.made = setF s.made c (s.made c + 1)) ∨
    (∃ q, s'.made = setF s.made q 0) := by
  cases st with
  | create c o kind r h _ _ hl _ hroom =>
    obtain ⟨m, hm, -⟩ := hl
    by_cases hq : Quota kind
    · exact Or.inr (Or.inl ⟨c, m, hm, hroom hq m hm, by unfold createPost charge; rw [if_pos hq]; rfl⟩)
    · exact Or.inl (by unfold createPost charge; rw [if_neg hq]; rfl)
  | memCreate => exact Or.inl (by unfold memCreatePost createPost charge; rw [if_neg (by simp [Quota])]; rfl)
  | spawn c m child verified o r h => exact Or.inr (Or.inr ⟨child, rfl⟩)
  | exit p => exact Or.inr (Or.inr ⟨p, rfl⟩)
  | revoke s' c h k _ R => exact Or.inl R.made
  | copy | mint | transfer | move | delete | send | sendBlock | recv
    | recvBlock | reply | signal | wait | asMap | asUnmap | memSeal | threadJoin
    | threadLeave | threadLeaveLeader | maskSet | setPrio => exact Or.inl rfl

/-- **No process has made more than the largest limit.** -/
theorem made_bounded {P : Plat} (L : Nat) (hL : ∀ m, P.limitOf m ≤ L) {s : St}
    (hr : Reachable P s) : ∀ p, s.made p ≤ L := by
  induction hr with
  | boot => intro p; exact Nat.zero_le _
  | step _ st ih =>
    intro p
    rcases made_of_step st with h | ⟨c, m, _, hlt, h⟩ | ⟨q, h⟩ <;> rw [h]
    · exact ih p
    · rw [setF_apply]; split
      · have := hL m; omega
      · exact ih p
    · rw [setF_apply]; split
      · exact Nat.zero_le _
      · exact ih p

end Formal.Cap

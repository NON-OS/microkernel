/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The share rule of one inbox (src/ipc/nonos_inbox/budget.rs, NKA-2026-007), as
built: a message from sender group `g` costing `c` is held only when the
total, the bytes of the inbox, `g` bytes and `g` slots all stay within their
maxima; the kernel (sender 0) counts against the total and the inbox only.

What it gives, and what it does not:
- take_bounded, lowers_bounded: a message taken, or any release, keeps
  every group within SHARE_BYTES_MAX bytes and half the slots, so from the
  empty inbox no group ever holds more, whatever it sends.
- one_flooder_leaves_room: while at most one other group holds anything,
  a group within its own share is refused only for the total, never for
  this inbox bytes or slots.
- two_flooders_fill: two groups at their shares fill the bytes of the inbox, so
  the message of a third group is refused although it holds nothing. The share
  stops one flooder, not two.

So the share bounds one sender, not a coalition. Senders working together
are outside it, and so is the shared total they spend across inboxes:
today MkIpcSendToPid needs only ambient IPC to reach another process
reply inbox, so about six groups at their 8 MiB fill the total and every
large send is refused system-wide (H-51). That case stays outside this
statement until H-51 closes; SendToPid.lean states the rule that closes it.
-/

namespace Formal.Cap.InboxShare

abbrev Group := Nat

def TOTAL_MAX : Nat := 96 * 2 ^ 20
def INBOX_MAX : Nat := 16 * 2 ^ 20
def SHARE_MAX : Nat := INBOX_MAX / 2

structure Held where
  bytes : Nat
  slotShare : Nat
  share : Group → Nat × Nat   -- (bytes, slots)

def fits (held max c : Nat) : Bool := decide (held + c ≤ max)

/-- The share of the sender after a message of cost `c`; the kernel has none. -/
def charge (s : Group → Nat × Nat) (g : Group) (c : Nat) : Group → Nat × Nat :=
  fun x => if g ≠ 0 ∧ x = g then ((s g).1 + c, (s g).2 + 1) else s x

/-- The admission check on `Held` in budget.rs: `some (total', held')` when the message is taken. -/
def take (h : Held) (total : Nat) (g : Group) (c : Nat) : Option (Nat × Held) :=
  if !fits total TOTAL_MAX c || !fits h.bytes INBOX_MAX c then none
  else if g ≠ 0 ∧ (!fits (h.share g).1 SHARE_MAX c || decide ((h.share g).2 ≥ h.slotShare)) then none
  else some (total + c, { h with bytes := h.bytes + c, share := charge h.share g c })

/-- The per-group bound. -/
def Bounded (h : Held) : Prop :=
  ∀ g, g ≠ 0 → (h.share g).1 ≤ SHARE_MAX ∧ (h.share g).2 ≤ h.slotShare

theorem take_bounded (h : Held) (total g c : Nat) (t' : Nat) (h' : Held)
    (hb : Bounded h) (ha : take h total g c = some (t', h')) : Bounded h' := by
  unfold take at ha
  split at ha
  · cases ha
  · split at ha
    · cases ha
    · rename_i h1 h2
      cases ha
      intro x hx
      simp only [charge]
      by_cases hxg : x = g
      · subst hxg
        simp only [hx, ne_eq, not_false_eq_true, and_self, if_true]
        simp [fits] at h2
        have := h2 hx
        omega
      · simp only [hxg, and_false, if_false]; exact hb x hx

/-- Release only lowers what a group holds, so the bound survives it too; as a
    model step it is any change that lowers bytes and shares. -/
def Lowers (h h' : Held) : Prop :=
  h'.slotShare = h.slotShare ∧ ∀ g, (h'.share g).1 ≤ (h.share g).1 ∧ (h'.share g).2 ≤ (h.share g).2

theorem lowers_bounded (h h' : Held) (hb : Bounded h) (hl : Lowers h h') : Bounded h' := by
  intro g hg
  have := hb g hg; have := hl.2 g
  rw [hl.1]; omega

/-- While at most one other group holds anything here, and the inbox holds
    only what the groups hold, a group within its share is refused only for
    the global total. -/
theorem one_flooder_leaves_room (h : Held) (total g o c : Nat)
    (hb : Bounded h)
    (honly : h.bytes = (h.share g).1 + (h.share o).1)
    (ho : o ≠ 0)
    (hmine : (h.share g).1 + c ≤ SHARE_MAX) (hslot : (h.share g).2 < h.slotShare)
    (htot : total + c ≤ TOTAL_MAX) :
    (take h total g c).isSome := by
  have hob := (hb o ho).1
  unfold take
  have e1 : fits total TOTAL_MAX c = true := by simp [fits]; omega
  have e2 : fits h.bytes INBOX_MAX c = true := by
    simp [fits, SHARE_MAX, INBOX_MAX] at *; omega
  have e3 : fits (h.share g).1 SHARE_MAX c = true := by simp [fits]; omega
  have e4 : decide ((h.share g).2 ≥ h.slotShare) = false := by simp; omega
  simp [e1, e2, e3, e4]

/-- Two groups at their byte shares fill the inbox: a third group that holds
    nothing is refused. -/
theorem two_flooders_fill :
    ∃ (h : Held) (total : Nat), Bounded h ∧ (h.share 3).1 = 0 ∧ (h.share 3).2 = 0 ∧
      total + 1 ≤ TOTAL_MAX ∧ take h total 3 1 = none := by
  refine ⟨{ bytes := INBOX_MAX, slotShare := 512,
            share := fun x => if x = 1 ∨ x = 2 then (SHARE_MAX, 1) else (0, 0) },
          INBOX_MAX, ?_, by simp, by simp, by simp [INBOX_MAX, TOTAL_MAX], ?_⟩
  · intro x _
    by_cases hx : x = 1 ∨ x = 2 <;> simp [hx]
  · simp [take, fits, INBOX_MAX, TOTAL_MAX]

end Formal.Cap.InboxShare

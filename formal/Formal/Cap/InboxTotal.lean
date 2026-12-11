/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The books every inbox shares (NKA-2026-008, src/ipc/nonos_inbox/budget.rs
and inbox.rs): the bytes waiting in all inboxes, held to total_cap (the
smaller of 96 MiB and half the kernel heap), and the bytes each thread group
has waiting in inboxes its own threads own, held to OWN_BYTES_MAX (8 MiB).
The per-inbox and per-sender checks are in InboxShare.lean.

- totalCap_le: the cap is at most 96 MiB, and at most half a known heap.
- take_total_le, release_total_le: the bytes waiting never pass the cap.
- take_own_le, release_own_le: no group holds more than 8 MiB in its own
  inboxes, whatever it takes and gives back.
- other_inbox_not_own: a message into an inbox the group of the sender does not
  own leaves the count of the group unchanged. What it spends there is
  bounded only by the shared total and the half share of each inbox: a capsule
  sending into services that never read still uses the total, as the
  commit says.
-/

namespace Formal.Cap.InboxTotal

abbrev Group := Nat

def TOTAL_BYTES_MAX : Nat := 96 * 2 ^ 20
def OWN_BYTES_MAX : Nat := 8 * 2 ^ 20

/-- `total_cap`: half the heap, at most 96 MiB; 96 MiB when the heap size
    is not known yet. -/
def totalCap (heap : Nat) : Nat := if heap = 0 then TOTAL_BYTES_MAX else min TOTAL_BYTES_MAX (heap / 2)

theorem totalCap_le (heap : Nat) :
    totalCap heap ≤ TOTAL_BYTES_MAX ∧ (heap ≠ 0 → totalCap heap ≤ heap / 2) := by
  unfold totalCap
  by_cases h : heap = 0
  · simp [h]
  · simp only [h, if_false]; omega

structure Books where
  bytes : Nat
  own : Group → Nat

/-- Whether a message is charged to the allowance of its group: into an inbox
    the group of the sender owns, from a sender that is not the kernel. -/
def charged (own : Bool) (g : Group) : Bool := own && g != 0

/-- The count of each group, with `f` applied to `g` when `b` says the
    message is charged. -/
def ownAfter (k : Books) (g : Group) (b : Bool) (f : Nat → Nat) : Group → Nat :=
  fun x => if b && x == g then f (k.own g) else k.own x

/-- The shared part of the admission check: a message of cost `c` from
    group `g`, `own` when the inbox belongs to `g` group. -/
def take (k : Books) (cap : Nat) (g : Group) (own : Bool) (c : Nat) : Option Books :=
  if cap < k.bytes + c then none
  else if charged own g && decide (OWN_BYTES_MAX < k.own g + c) then none
  else some { bytes := k.bytes + c, own := ownAfter k g (charged own g) (· + c) }

/-- What a dequeue gives back, with the `own` the message was taken with. -/
def release (k : Books) (g : Group) (own : Bool) (c : Nat) : Books :=
  { bytes := k.bytes - c, own := ownAfter k g (charged own g) (· - c) }

theorem take_total_le (k k' : Books) (cap g c : Nat) (own : Bool)
    (h : take k cap g own c = some k') : k'.bytes ≤ cap := by
  unfold take at h
  by_cases h1 : cap < k.bytes + c
  · simp [h1] at h
  · by_cases h2 : (charged own g && decide (OWN_BYTES_MAX < k.own g + c)) = true
    · simp only [h1, h2, if_false, if_true] at h; cases h
    · simp only [h1, h2, if_false] at h; cases h; simp only; omega

theorem release_total_le (k : Books) (cap g c : Nat) (own : Bool)
    (hk : k.bytes ≤ cap) : (release k g own c).bytes ≤ cap := by
  simp only [release]; omega

theorem take_own_le (k k' : Books) (cap g c : Nat) (own : Bool)
    (hk : ∀ x, k.own x ≤ OWN_BYTES_MAX)
    (h : take k cap g own c = some k') : ∀ x, k'.own x ≤ OWN_BYTES_MAX := by
  intro x
  unfold take at h
  by_cases h1 : cap < k.bytes + c
  · simp [h1] at h
  · by_cases h2 : (charged own g && decide (OWN_BYTES_MAX < k.own g + c)) = true
    · simp only [h1, h2, if_false, if_true] at h; cases h
    · simp only [h1, h2, if_false] at h
      cases h
      simp only [ownAfter]
      by_cases h3 : (charged own g && x == g) = true
      · rw [if_pos h3]
        have hc : charged own g = true := by simp at h3; exact h3.1
        simp [hc] at h2
        omega
      · rw [if_neg h3]; exact hk x

theorem release_own_le (k : Books) (g c : Nat) (own : Bool)
    (hk : ∀ x, k.own x ≤ OWN_BYTES_MAX) : ∀ x, (release k g own c).own x ≤ OWN_BYTES_MAX := by
  intro x
  simp only [release, ownAfter]
  split
  · have := hk g; omega
  · exact hk x

theorem other_inbox_not_own (k k' : Books) (cap g c : Nat)
    (h : take k cap g false c = some k') : k'.own = k.own := by
  unfold take at h
  by_cases h1 : cap < k.bytes + c
  · simp [h1] at h
  · simp [h1, charged] at h
    cases h
    funext x
    simp [ownAfter]

end Formal.Cap.InboxTotal

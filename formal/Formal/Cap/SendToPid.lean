/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The rule that closes H-51, stated ahead of the code. MkIpcSendToPid needs
only ambient IPC today and reaches any process's proc.<pid> inbox, which is
read only for replies, so about six groups at their 8 MiB fill the shared
inbox total and every large send is refused system-wide. The planned fix
delivers a send-to-pid only as a reply the target is waiting for, or to the
sender's parent or one of its children.

- reach_only: a delivered send-to-pid is a pending reply, to the parent, or
  to a child. Nothing else reaches the inbox.
- stranger_refused: a sender that is neither related to the target nor owes
  it a reply is refused, however many such senders there are.
- stranger_sends_le_asked, replies_le_requests: over any trace, the replies one process delivers to
  another number at most the requests the target sent it. An unrelated
  process can put into a target's inbox only what the target asked for.

When TCB's MkIpcSendToPid change lands, its pure rule is to be extracted and
shown equal to `mayReach`; until then this is the statement it is held to.
-/

namespace Formal.Cap.SendToPid

abbrev Pid := Nat

structure World where
  parent : Pid → Option Pid
  /-- Replies `s` owes `t`: requests `t` sent `s` not yet answered. -/
  owed : Pid → Pid → Nat

def related (w : World) (s t : Pid) : Prop := w.parent s = some t ∨ w.parent t = some s

instance (w : World) (s t : Pid) : Decidable (related w s t) := by
  unfold related; infer_instance

/-- Whether `s` may send to `t`'s proc inbox. -/
def mayReach (w : World) (s t : Pid) : Bool := decide (0 < w.owed s t) || decide (related w s t)

theorem reach_only (w : World) (s t : Pid) (h : mayReach w s t = true) :
    0 < w.owed s t ∨ w.parent s = some t ∨ w.parent t = some s := by
  unfold mayReach related at h
  simp at h
  rcases h with h | h | h
  · exact Or.inl h
  · exact Or.inr (Or.inl h)
  · exact Or.inr (Or.inr h)

theorem stranger_refused (w : World) (t : Pid) (senders : List Pid)
    (h : ∀ s ∈ senders, w.owed s t = 0 ∧ ¬ related w s t) :
    ∀ s ∈ senders, mayReach w s t = false := by
  intro s hs
  have ⟨h1, h2⟩ := h s hs
  simp [mayReach, h1, h2]

/-- What happens: `t` asks `s` (a request, which opens one reply), or `s`
    sends to `t`'s proc inbox. -/
inductive Event where
  | request (t s : Pid)
  | send (s t : Pid)

def openReply (w : World) (s t : Pid) : World :=
  { w with owed := fun a b => if a = s ∧ b = t then w.owed s t + 1 else w.owed a b }

/-- A delivered reply answers one request; a send to a relative uses none. -/
def useReply (w : World) (s t : Pid) : World :=
  if 0 < w.owed s t then
    { w with owed := fun a b => if a = s ∧ b = t then w.owed s t - 1 else w.owed a b }
  else w

/-- One step: the world after it, and whether a send was delivered. -/
def step (w : World) : Event → World × Bool
  | .request t s => (openReply w s t, false)
  | .send s t => if mayReach w s t then (useReply w s t, true) else (w, false)

/-- Replies `s` delivered to `t` while unrelated, and requests `t` sent `s`. -/
def count (s t : Pid) : World → List Event → Nat × Nat
  | _, [] => (0, 0)
  | w, e :: es =>
    let r := count s t (step w e).1 es
    match e with
    | .request t' s' => if t' = t ∧ s' = s then (r.1, r.2 + 1) else r
    | .send s' t' =>
      if s' = s ∧ t' = t ∧ (step w e).2 = true ∧ ¬ related w s t then (r.1 + 1, r.2) else r

/-- The parents never change in this model: spawning and reparenting are not
    events here, so `related` is fixed for the whole trace. -/
theorem step_parent (w : World) (e : Event) : (step w e).1.parent = w.parent := by
  cases e with
  | request t s => rfl
  | send s t =>
    simp only [step]
    split
    · simp only [useReply]; split <;> rfl
    · rfl

theorem replies_le_requests (s t : Pid) (es : List Event) :
    ∀ w : World, (count s t w es).1 ≤ w.owed s t + (count s t w es).2 := by
  induction es with
  | nil => intro w; simp [count]
  | cons e es ih =>
    intro w
    have ihw := ih (step w e).1
    have hrel : related (step w e).1 s t ↔ related w s t := by
      unfold related; rw [step_parent]
    cases e with
    | request t' s' =>
      simp only [count]
      have ho : (step w (.request t' s')).1.owed s t =
          if s' = s ∧ t' = t then w.owed s t + 1 else w.owed s t := by
        simp only [step, openReply]
        by_cases h : s' = s ∧ t' = t
        · rw [if_pos ⟨h.1.symm, h.2.symm⟩, if_pos h, h.1, h.2]
        · rw [if_neg (fun h' => h ⟨h'.1.symm, h'.2.symm⟩), if_neg h]
      rw [ho] at ihw
      by_cases h : t' = t ∧ s' = s
      · rw [if_pos h]; rw [if_pos ⟨h.2, h.1⟩] at ihw; simp only; omega
      · rw [if_neg h]; rw [if_neg (fun h' => h ⟨h'.2, h'.1⟩)] at ihw; omega
    | send s' t' =>
      simp only [count]
      by_cases hm : s' = s ∧ t' = t ∧ (step w (.send s' t')).2 = true ∧ ¬ related w s t
      · rw [if_pos hm]
        obtain ⟨hs, ht, hd, hr⟩ := hm
        subst hs; subst ht
        -- delivered and unrelated: it was a reply, and it used one
        have hreach : mayReach w s' t' = true := by
          simp only [step] at hd; split at hd
          · assumption
          · cases hd
        have hpos : 0 < w.owed s' t' := by
          unfold mayReach at hreach; simp [hr] at hreach; exact hreach
        have ho : (step w (.send s' t')).1.owed s' t' = w.owed s' t' - 1 := by
          simp [step, hreach, useReply, hpos]
        rw [ho] at ihw
        simp only; omega
      · rw [if_neg hm]
        -- otherwise the owed count can only have gone down by a reply used
        have hle : (step w (.send s' t')).1.owed s t ≤ w.owed s t := by
          simp only [step]
          split
          · simp only [useReply]
            split
            · simp only
              split
              · rename_i _ _ h; rw [h.1, h.2]; omega
              · exact Nat.le_refl _
            · exact Nat.le_refl _
          · exact Nat.le_refl _
        omega

/-- From a world in which `t` is owed nothing by `s`, an unrelated `s`
    delivers to `t` at most as many messages as `t` asked of it. -/
theorem stranger_sends_le_asked (s t : Pid) (es : List Event) (w : World)
    (h0 : w.owed s t = 0) : (count s t w es).1 ≤ (count s t w es).2 := by
  have := replies_le_requests s t es w
  omega

end Formal.Cap.SendToPid

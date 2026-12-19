/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The local link rule of the Mesh (userland/tide_mesh/src/link.rs): a packet
passes the door only from a link-local address (169.254.0.0/16 or
fe80::/10) and with the hop limit it was sent with, 255; and the first
machine the door admits is the only one it admits after. `admits` makes
the checks the door of link.rs makes, in its order.
formal/scripts/door_diff.sh runs both on the same packets.

Proven: an admitted packet is link-local and arrived with 255 hops
(`admitted_on_link`); once a door holds a peer, it admits that peer alone
and keeps it (`admit_keeps_peer`); over any packets, every machine a fresh
door admits is the first one it admitted (`one_peer`).
-/

namespace Formal.Mesh

def HOPS : Nat := 255

inductive Addr where
  | v4 (a : List UInt8)
  | v6 (a : List UInt8)
  deriving DecidableEq

def Addr.linkLocal : Addr → Bool
  | .v4 a => a.getD 0 0 == 169 && a.getD 1 0 == 254
  | .v6 a => a.getD 0 0 == 0xfe && (a.getD 1 0 &&& 0xc0) == 0x80

/-- How a packet arrived: who sent it, and its hop limit on arrival. -/
structure Seen where
  src : Addr
  hops : Nat

/-- The refusals of tide_mesh/src/error.rs the pairing can return. -/
inductive Refusal where
  | offLink
  | other
  | order
  | code
  deriving DecidableEq

/-- The peer the door admits, once it has admitted one. -/
abbrev Door := Option Addr

def admits (door : Door) (seen : Seen) : Except Refusal Door :=
  if !seen.src.linkLocal || seen.hops != HOPS then .error .offLink
  else match door with
    | some peer => if peer ≠ seen.src then .error .other else .ok (some seen.src)
    | none => .ok (some seen.src)

theorem admitted_on_link {door door' : Door} {seen : Seen}
    (h : admits door seen = .ok door') :
    seen.src.linkLocal = true ∧ seen.hops = HOPS ∧ door' = some seen.src := by
  unfold admits at h
  by_cases hl : seen.src.linkLocal = true <;> by_cases hh : seen.hops = HOPS <;>
    simp_all [bne] <;> split at h <;> (try split at h) <;> simp_all

theorem admit_keeps_peer {peer : Addr} {door' : Door} {seen : Seen}
    (h : admits (some peer) seen = .ok door') : seen.src = peer ∧ door' = some peer := by
  unfold admits at h
  split at h
  · cases h
  · simp only at h
    split at h
    · cases h
    · rename_i hp
      simp only [Decidable.not_not] at hp
      cases h
      exact ⟨hp.symm, by rw [hp]⟩

/-- The senders of the packets a door admits, in order. -/
def admitted : Door → List Seen → List Addr
  | _, [] => []
  | d, s :: ss =>
    match admits d s with
    | .ok d' => s.src :: admitted d' ss
    | .error _ => admitted d ss

theorem admitted_from_peer (peer : Addr) (ss : List Seen) :
    ∀ a ∈ admitted (some peer) ss, a = peer := by
  induction ss with
  | nil => simp [admitted]
  | cons s ss ih =>
    intro a ha
    simp only [admitted] at ha
    split at ha
    · rename_i d' hd
      have ⟨hs, hd'⟩ := admit_keeps_peer hd
      subst hd'
      cases ha with
      | head => exact hs
      | tail _ h => exact ih a h
    · exact ih a ha

theorem one_peer (ss : List Seen) :
    ∀ a ∈ admitted none ss, ∀ b ∈ admitted none ss, a = b := by
  induction ss with
  | nil => simp [admitted]
  | cons s ss ih =>
    simp only [admitted]
    split
    · rename_i d' hd
      have hd' := (admitted_on_link hd).2.2
      subst hd'
      have hp := admitted_from_peer s.src ss
      intro a ha b hb
      have ea : a = s.src := by
        cases ha with
        | head => rfl
        | tail _ h => exact hp a h
      have eb : b = s.src := by
        cases hb with
        | head => rfl
        | tail _ h => exact hp b h
      rw [ea, eb]
    · exact ih

end Formal.Mesh

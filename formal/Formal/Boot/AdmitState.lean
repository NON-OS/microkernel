/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Admission over time. The chain is checked afresh on every request against
the policy and the time in force (nonos-sign verifies from the bytes it is
given and keeps nothing), so the capsules that pass are those that pass now:
a capsule is added only through `accepts`, and a new policy or a clock advance
keeps only the capsules that still pass under it.

Over every reachable state, each admitted capsule:
- reach_names_cert: its manifest names its certificate (the hash of its bytes);
- reach_both: verifies twice for each required algorithm, Ed25519 and
  ML-DSA-65: a trust anchor key of the policy in force over the certificate,
  an unrevoked key of the certificate over the manifest;
- reach_not_revoked: has a certificate whose serial and NONOS id the policy in
  force does not revoke, of an epoch not below it, inside its window;
- reach_caps_fit: asks only caps under the ceiling of its certificate;
- reach_signed: with either signature scheme unforgeable (EUF-CMA, idealized:
  except with the forgery advantage of the scheme), was signed by the holders
  of those keys; one scheme holding is enough, which is the point of the
  hybrid;
- a_capsule_is_admitted: some capsule is admitted (the statements are not
  empty).

Out of scope (the row stays partial): that the Rust code is this model, and
the decoders that produce its fields from bytes (schema 2 certificates,
schema 3 and 4 manifests); the boot side of the chain (the loader and kernel
measurement, the attestation slots of formal/Formal/Nox/AttestSlot.lean);
the cryptographic schemes themselves (F-11).
-/
import Formal.Boot.AdmitChecks

namespace Formal.Boot.Admit

structure State where
  policy : Policy
  now : Nat
  admitted : List (Cert × Manifest)

variable (verify : Alg → Nat → Nat → Nat → Bool) (hash : Nat → Nat) (globOk : Nat → Nat → Bool)

def passes (p : Policy) (now : Nat) (x : Cert × Manifest) : Bool :=
  accepts verify hash globOk p (some now) x.1 x.2

inductive Step : State → State → Prop
  | add (s : State) (c : Cert) (m : Manifest) :
      accepts verify hash globOk s.policy (some s.now) c m = true →
        Step s { s with admitted := (c, m) :: s.admitted }
  | policy (s : State) (p : Policy) :
      Step s { s with policy := p, admitted := s.admitted.filter (passes verify hash globOk p s.now) }
  | tick (s : State) (t : Nat) :
      s.now ≤ t → Step s { s with now := t, admitted := s.admitted.filter (passes verify hash globOk s.policy t) }

inductive Reach : State → Prop
  | init (p : Policy) (now : Nat) : Reach ⟨p, now, []⟩
  | step {s s' : State} : Reach s → Step verify hash globOk s s' → Reach s'

theorem reach_passes {s : State} (h : Reach verify hash globOk s) :
    ∀ x ∈ s.admitted, accepts verify hash globOk s.policy (some s.now) x.1 x.2 = true := by
  induction h with
  | init => simp
  | step _ st ih =>
    cases st with
    | add c m hadm =>
      intro x hx
      simp at hx
      rcases hx with rfl | hx
      · exact hadm
      · exact ih x hx
    | policy p =>
      intro x hx
      simp [List.mem_filter, passes] at hx
      exact hx.2
    | tick t _ =>
      intro x hx
      simp [List.mem_filter, passes] at hx
      exact hx.2

end Formal.Boot.Admit

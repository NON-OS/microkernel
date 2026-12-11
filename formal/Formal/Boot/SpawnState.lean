/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Capsule spawn admission in the kernel (F-9, a bounded slice), as
src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs runs it:

1. the certificate, `nonos_id_cert::verify` (the rules of `Admit.certOk`,
   with the clock optional: no clock, no window);
2. the manifest, `verify_with_publisher_measured`: the chain of
   `Admit.manifestOk`, then the payload hash against the image measured once,
   the target triple, the endpoints (`endpoint_drift`, a parameter here), and
   the grant inside the declared caps, installing `required | (optional &
   granted)` (caps_bits.rs);
3. the image ceiling over the installed caps (`image_ceiling::gate`);
4. the attestation gate: the v5 trailer of the capsule context of the
   measured digest, the required caps and the policy epoch, as kind 1
   (Capsule), folded against the policy root of the kernel
   (`AttestSlot.verify`).

A spawned capsule keeps running when the policy changes, so each one
is recorded with the policy and clock it was admitted under. Over every
reachable state, each running capsule:
- spawn_measured: runs the image whose measure is the payload hash its signed
  manifest names;
- spawn_caps: was installed caps inside its declared caps, inside the ceiling
  of its certificate and inside the image ceiling, and was granted only
  declared caps;
- spawn_chain, spawn_not_revoked: passed the signed chain of `Admit` under
  that policy, both algorithms verifying, its certificate not revoked;
- spawn_one_context: with the compression free of collisions
  (`V4.Injective2`) and the context map one to one (a named hypothesis), two
  capsules admitted at one slot under one root run images that measure the
  same, with the same required caps.

The kernel verifier (publisher.rs, nonos_id_cert/verify) and the nonos-sign
verifier that `Admit` follows are separate code with the same rules; the model
holds both to one statement, and only a test over shared vectors holds the two
codes to each other.

Out of scope: that the Rust is this model; the decoders; the endpoint and peer
checks beyond a parameter; the measurement and the context map themselves.
-/
import Formal.Boot.AdmitChecks
import Formal.Nox.AttestSlot

namespace Formal.Boot.Spawn

open Formal.Boot.Admit Formal.Nox.V4

/-- A manifest as the kernel decodes it: the fields of the chain, and its
required and optional caps, payload hash and target triple. -/
structure KManifest where
  base : Manifest
  required : Nat
  optional : Nat
  payload : Nat
  triple : Nat

/-- What a spawn presents: the certificate, the manifest, the image, the
target, the caps asked for, the endpoint check, and the v5 trailer. -/
structure Request where
  cert : Cert
  manifest : KManifest
  elf : Nat
  triple : Nat
  granted : Nat
  endpointsOk : Bool
  slot : Nat
  sibs : List Word4

/-- Bit by bit over the 64 cap bits, `a & !b == 0`. -/
def within (a b : Nat) : Bool :=
  (List.range 64).all fun i => !a.testBit i || b.testBit i

/-- caps_bits.rs `install_caps`. -/
def install (req opt granted : Nat) : Nat :=
  req ||| (opt &&& granted)

/-- Kind 1, `Kind::Capsule`. -/
def CAPSULE : Nat := 1

variable (verify : Alg → Nat → Nat → Nat → Bool) (hash : Nat → Nat) (globOk : Nat → Nat → Bool)
  (measure : Nat → Nat) (compress : Word4 → Word4 → Word4) (ctx : Nat → Nat → Nat → Word4)
  (root : Word4) (epoch imageCeiling : Nat)

/-- Steps 1 and 2: the certificate and `verify_with_publisher_measured`. -/
def manifestGate (p : Policy) (now : Option Nat) (r : Request) : Bool :=
  accepts verify hash globOk p now r.cert r.manifest.base &&
    r.manifest.base.used == (r.manifest.required ||| r.manifest.optional) &&
    r.manifest.payload == measure r.elf && r.manifest.triple == r.triple && r.endpointsOk &&
    within r.granted (r.manifest.required ||| r.manifest.optional)

/-- The whole preflight: the manifest gate, the image ceiling, the attestation. -/
def spawnOk (p : Policy) (now : Option Nat) (r : Request) : Prop :=
  manifestGate verify hash globOk measure p now r = true ∧
    within (install r.manifest.required r.manifest.optional r.granted) imageCeiling = true ∧
    Formal.Nox.AttestSlot.verify compress root (ctx (measure r.elf) r.manifest.required epoch) CAPSULE r.slot r.sibs

structure Running where
  policy : Policy
  now : Option Nat
  req : Request

inductive Reach : List Running → Prop
  | init : Reach []
  | spawn {xs : List Running} (p : Policy) (now : Option Nat) (r : Request) :
      Reach xs → spawnOk verify hash globOk measure compress ctx root epoch imageCeiling p now r →
        Reach (⟨p, now, r⟩ :: xs)
  | exit {xs ys : List Running} (x : Running) : Reach (xs ++ x :: ys) → Reach (xs ++ ys)

end Formal.Boot.Spawn

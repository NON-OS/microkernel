/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

A model of the signed chain a capsule is admitted under (F-9, a bounded
slice): nonos-sign/src/verify/cert.rs (`verify_cert`) and
nonos-sign/src/verify/manifest.rs (`verify_manifest`), called in that order
by nonos-sign/src/cli/verify_manifest.rs with the required set
{Ed25519, ML-DSA-65}. Each check below is one function of the Rust, written
from it:

- the certificate (schema 2): its trust anchor epoch is not below that of
  the policy, its serial and its NONOS id are not revoked, the time, when a
  clock is given, is in its window, its trust anchor signatures name only required algorithms and each
  at most once, and for each required algorithm one policy key of that
  algorithm, in its own window, verifies the signature of that algorithm over
  the signed region;
- the manifest (schema 3, and schema 4 with its peer list, which decode to
  the same fields): its certificate id is the hash of the certificate bytes,
  its namespace matches a glob of the certificate, its required and optional
  caps lie under the ceiling of the certificate, and for each required
  algorithm one publisher signature of that algorithm, by a key not revoked
  in the policy, verifies under the first certificate key with its key id,
  of the same algorithm.

The bytes, keys, messages, signatures and namespaces are numbers; the
signature check `verify`, the hash `hash` and the glob match `globOk` are
parameters, never axioms. What the signatures mean is a named hypothesis
(`Unforgeable`), taken by the theorems that need it: EUF-CMA, idealized, so
the theorems hold except with the forgery advantage of the scheme.
-/

import Formal.Boot.AdmitTypes

namespace Formal.Boot.Admit

variable (verify : Alg → Nat → Nat → Nat → Bool) (hash : Nat → Nat) (globOk : Nat → Nat → Bool)

/-- `key_in_window`: with no clock the window is not applied. -/
def inWindow (k : TaKey) : Option Nat → Bool
  | none => true
  | some t => decide (k.validFrom ≤ t) && (k.validUntil == 0 || decide (t < k.validUntil))

/-- `verify_alg` of cert.rs: the first trust anchor signature of `a`, and one
policy key of `a` in its window that verifies it. -/
def taOk (p : Policy) (c : Cert) (now : Option Nat) (a : Alg) : Bool :=
  match c.taSigs.find? (·.alg == a) with
  | none => false
  | some s => p.keys.any fun k => k.alg == a && inWindow k now && verify a k.pub c.region s.sig

/-- Every trust anchor signature names a required algorithm, none twice. -/
def algsOk : List Alg → Bool
  | [] => true
  | a :: rest => required.contains a && !rest.contains a && algsOk rest

/-- The window of the certificate, applied only with a clock. -/
def certWindow (c : Cert) : Option Nat → Bool
  | none => true
  | some t => decide (c.validFrom ≤ t) && decide (t < c.validUntil)

def certOk (p : Policy) (c : Cert) (now : Option Nat) : Bool :=
  decide (p.epoch ≤ c.taEpoch) && !p.revokedSerials.contains c.serial &&
    !p.revokedIds.contains c.nonosId && certWindow c now &&
    algsOk (c.taSigs.map (·.alg)) && required.all (taOk verify p c now)

/-- The caps check of manifest.rs, `used & !ceiling == 0`, bit by bit. -/
def capsFit (used ceiling : Nat) : Bool :=
  (List.range 64).all fun i => !used.testBit i || ceiling.testBit i

/-- `verify_alg` of manifest.rs: one signature of `a` by a key not revoked,
verifying under the first certificate key with its id, of algorithm `a`. -/
def pubOk (p : Policy) (c : Cert) (m : Manifest) (a : Alg) : Bool :=
  m.pubSigs.any fun s =>
    s.alg == a && !p.revokedPubKeys.contains s.keyId &&
      match c.pubKeys.find? (·.keyId == s.keyId) with
      | none => false
      | some k => k.alg == a && verify a k.pub m.region s.sig

def manifestOk (p : Policy) (c : Cert) (m : Manifest) : Bool :=
  hash c.bytes == m.certId && c.globs.any (globOk · m.ns) && capsFit m.used c.ceiling &&
    required.all (pubOk verify p c m)

/-- The chain: the certificate, then the manifest under it. -/
def accepts (p : Policy) (now : Option Nat) (c : Cert) (m : Manifest) : Bool :=
  certOk verify p c now && manifestOk verify hash globOk p c m

/-- EUF-CMA, idealized: every signature `verify` accepts under `pub` for `a`
was made by the holder of `pub` (`signed a pub msg`). A real scheme meets it
except with its forgery advantage, and so do the theorems that take it. -/
def Unforgeable (signed : Alg → Nat → Nat → Prop) (a : Alg) : Prop :=
  ∀ pub msg sig, verify a pub msg sig = true → signed a pub msg

end Formal.Boot.Admit

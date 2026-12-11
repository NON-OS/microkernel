/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors
SPDX-License-Identifier: AGPL-3.0-or-later
-/
/-! The fields seen by the capsule admission checks. -/

namespace Formal.Boot.Admit

inductive Alg
  | ed25519
  | mldsa65
  deriving DecidableEq, Repr

/-- Both, each once: `REQUIRED` of nonos-sign/src/cli/verify_manifest.rs. -/
def required : List Alg := [.ed25519, .mldsa65]

structure Sig where
  alg : Alg
  keyId : Nat
  sig : Nat

structure TaKey where
  alg : Alg
  pub : Nat
  validFrom : Nat
  /-- 0: no end. -/
  validUntil : Nat

structure Policy where
  epoch : Nat
  keys : List TaKey
  revokedSerials : List Nat
  revokedIds : List Nat
  revokedPubKeys : List Nat

structure PubKey where
  keyId : Nat
  alg : Alg
  pub : Nat

structure Cert where
  /-- The whole encoding, which the certificate id hashes. -/
  bytes : Nat
  /-- The signed region, which the trust anchor signs. -/
  region : Nat
  serial : Nat
  nonosId : Nat
  taEpoch : Nat
  validFrom : Nat
  validUntil : Nat
  globs : List Nat
  ceiling : Nat
  pubKeys : List PubKey
  taSigs : List Sig

structure Manifest where
  region : Nat
  certId : Nat
  ns : Nat
  /-- `required_caps | optional_caps`. -/
  used : Nat
  pubSigs : List Sig

end Formal.Boot.Admit

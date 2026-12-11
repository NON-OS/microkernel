/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

No key over the deployed NOX set. `surface` lists every state-changing
external function of the twelve contracts with who may call it: anyone
(`open`, which also covers a function whose effect is scoped to the machine of the caller, order or credit), or only contracts of the set
(`paired`). `edges` lists every call one contract of the set makes into a
paired function of another, with the external function it starts from.
nox/vyper/tests/test_deploy_privilege.py holds both tables to the compiled
code: the names are the ABI of each contract exactly, and every paired function
refuses an ordinary account on the deployed set.

The set holds the existing $NOX token (0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA)
and deploys no token of its own. $NOX is outside the set: the set calls only
its open ERC-20 functions (transfer, transferFrom, approve), and no gate
here names it. What the set assumes of it is the hypothesis
`Formal.Nox.Token.Assumed` (18 decimals, a supply below 2^61 · 10^9),
checked on the chain by the deploy plan, never taken as an axiom.

Proved: the three verifier contracts change no state; every gate is open
or names contracts of the set; every call between contracts is one its
the gate of callee admits; and every such call starts from an open function,
directly or through one paired step. So no account outside the set holds
a call that others lack, and every privileged effect follows from a
public call that anyone may make. And every admission a gate grants is
exercised by some call: no contract holds a permission its code never
uses.
-/

namespace Formal.Nox.Deploy

inductive C
  | openings | verifier | quoteCheck | bond | settlement | jury | registry
  | proofBounty | forwarder | escrow | listings | anchor | tpmChallenge
  deriving DecidableEq, Repr

inductive Gate
  | open_
  | paired (by_ : List C)
  deriving DecidableEq, Repr

structure Entry where
  c : C
  name : String
  gate : Gate
  deriving DecidableEq, Repr

structure Edge where
  caller : C
  origin : String
  callee : C
  fn : String
  deriving DecidableEq, Repr

open C Gate in
/-- Every state-changing external function of the set, and its gate. -/
def surface : List Entry :=
  [ ⟨bond, "lock", paired [settlement, registry, proofBounty]⟩,
    ⟨bond, "unlock", paired [settlement, registry, proofBounty]⟩,
    ⟨bond, "slashFor", paired [settlement, registry, tpmChallenge]⟩,
    ⟨bond, "forfeit", paired [jury]⟩,
    ⟨bond, "seat", paired [jury]⟩, ⟨bond, "unseat", paired [jury]⟩,
    ⟨bond, "settleOwing", open_⟩,
    ⟨bond, "register", open_⟩, ⟨bond, "reattest", open_⟩, ⟨bond, "topUpBond", open_⟩,
    ⟨bond, "warm", open_⟩, ⟨bond, "requestExit", open_⟩, ⟨bond, "withdrawBond", open_⟩,
    ⟨bond, "claimRewards", open_⟩, ⟨bond, "withdrawCredit", open_⟩,
    ⟨bond, "proveEquivocation", open_⟩, ⟨bond, "proveContradiction", open_⟩,
    ⟨bond, "prune", open_⟩,
    ⟨jury, "open", paired [settlement, registry, proofBounty, tpmChallenge]⟩,
    ⟨jury, "draw", open_⟩, ⟨jury, "commitVote", open_⟩, ⟨jury, "revealVote", open_⟩,
    ⟨jury, "resolve", open_⟩, ⟨jury, "appeal", open_⟩, ⟨jury, "finalize", open_⟩,
    ⟨jury, "withdrawCredit", open_⟩,
    ⟨settlement, "onVerdict", paired [jury]⟩,
    ⟨settlement, "buy", open_⟩, ⟨settlement, "buyEscrowed", open_⟩,
    ⟨settlement, "challengeScore", open_⟩, ⟨settlement, "claimBounty", open_⟩,
    ⟨settlement, "claim_pool", open_⟩, ⟨settlement, "close", open_⟩,
    ⟨settlement, "collect", open_⟩, ⟨settlement, "confirm", open_⟩,
    ⟨settlement, "contest", open_⟩, ⟨settlement, "delist", open_⟩,
    ⟨settlement, "lapseBounty", open_⟩, ⟨settlement, "list", open_⟩,
    ⟨settlement, "open", open_⟩, ⟨settlement, "openVault", open_⟩,
    ⟨settlement, "post", open_⟩, ⟨settlement, "roll_pool", open_⟩,
    ⟨settlement, "settle", open_⟩, ⟨settlement, "topUp", open_⟩,
    ⟨settlement, "withdraw_credit", open_⟩,
    ⟨registry, "onVerdict", paired [jury]⟩,
    ⟨registry, "publish", open_⟩, ⟨registry, "attest", open_⟩,
    ⟨registry, "releaseLock", open_⟩, ⟨registry, "challenge", open_⟩,
    ⟨registry, "withdrawCredit", open_⟩,
    ⟨proofBounty, "onVerdict", paired [jury]⟩,
    ⟨proofBounty, "post", open_⟩, ⟨proofBounty, "postSealed", open_⟩,
    ⟨proofBounty, "commit", open_⟩, ⟨proofBounty, "reveal", open_⟩,
    ⟨proofBounty, "judge", open_⟩, ⟨proofBounty, "seal", open_⟩,
    ⟨proofBounty, "setSealKey", open_⟩, ⟨proofBounty, "withdrawCredit", open_⟩,
    ⟨forwarder, "allow", paired [escrow]⟩,
    ⟨escrow, "fund", open_⟩, ⟨escrow, "fundFrom", open_⟩, ⟨escrow, "deliver", open_⟩,
    ⟨escrow, "dispute", open_⟩, ⟨escrow, "release", open_⟩, ⟨escrow, "refund", open_⟩,
    ⟨escrow, "claim_pool", open_⟩, ⟨escrow, "roll_pool", open_⟩,
    ⟨escrow, "withdrawCredit", open_⟩,
    ⟨listings, "publish", open_⟩, ⟨listings, "withdraw", open_⟩,
    ⟨anchor, "anchor", open_⟩,
    ⟨tpmChallenge, "onVerdict", paired [jury]⟩,
    ⟨tpmChallenge, "challenge", open_⟩, ⟨tpmChallenge, "audit", open_⟩,
    ⟨tpmChallenge, "withdrawCredit", open_⟩ ]

open C in
/-- Every call into a paired function, from the external function it
starts in (internal steps elided). -/
def edges : List Edge :=
  [ ⟨jury, "draw", bond, "seat"⟩, ⟨jury, "resolve", bond, "unseat"⟩,
    ⟨jury, "finalize", bond, "unseat"⟩,
    ⟨jury, "resolve", bond, "forfeit"⟩, ⟨jury, "finalize", bond, "forfeit"⟩,
    ⟨jury, "finalize", settlement, "onVerdict"⟩, ⟨jury, "finalize", registry, "onVerdict"⟩,
    ⟨jury, "resolve", settlement, "onVerdict"⟩, ⟨jury, "resolve", registry, "onVerdict"⟩,
    ⟨registry, "attest", bond, "lock"⟩, ⟨registry, "releaseLock", bond, "unlock"⟩,
    ⟨registry, "challenge", jury, "open"⟩, ⟨registry, "onVerdict", bond, "slashFor"⟩,
    ⟨settlement, "list", bond, "lock"⟩, ⟨settlement, "claimBounty", bond, "lock"⟩,
    ⟨settlement, "delist", bond, "unlock"⟩, ⟨settlement, "lapseBounty", bond, "unlock"⟩,
    ⟨settlement, "onVerdict", bond, "unlock"⟩, ⟨settlement, "onVerdict", bond, "slashFor"⟩,
    ⟨settlement, "contest", jury, "open"⟩, ⟨settlement, "challengeScore", jury, "open"⟩,
    ⟨settlement, "openVault", jury, "open"⟩,
    ⟨jury, "finalize", proofBounty, "onVerdict"⟩, ⟨jury, "resolve", proofBounty, "onVerdict"⟩,
    ⟨proofBounty, "commit", bond, "lock"⟩, ⟨proofBounty, "judge", jury, "open"⟩,
    ⟨proofBounty, "judge", bond, "unlock"⟩, ⟨proofBounty, "onVerdict", bond, "unlock"⟩,
    ⟨escrow, "fundFrom", forwarder, "allow"⟩, ⟨escrow, "refund", forwarder, "allow"⟩,
    ⟨tpmChallenge, "challenge", jury, "open"⟩, ⟨tpmChallenge, "audit", jury, "open"⟩,
    ⟨tpmChallenge, "onVerdict", bond, "slashFor"⟩,
    ⟨jury, "finalize", tpmChallenge, "onVerdict"⟩, ⟨jury, "resolve", tpmChallenge, "onVerdict"⟩ ]

def admits : Gate → C → Bool
  | .open_, _ => true
  | .paired ks, k => ks.contains k

def gateOf (c : C) (n : String) : Option Gate :=
  (surface.find? (fun e => e.c == c && e.name == n)).map (·.gate)

def isOpen (c : C) (n : String) : Bool := gateOf c n == some .open_

/-- The verifier, its openings and the quote check change no state. -/
theorem verifiers_stateless :
    surface.all (fun e => e.c != .openings && e.c != .verifier && e.c != .quoteCheck) = true := by
  decide

/-- Every gate is open or names at least one contract of the set: none
names an account outside it. -/
theorem gates_name_only_the_set :
    surface.all (fun e => match e.gate with
      | .open_ => true
      | .paired ks => !ks.isEmpty) = true := by
  decide

/-- Every call between contracts is one the gate admits of its callee, from an
external function the caller has. -/
theorem every_call_is_admitted :
    edges.all (fun d => (gateOf d.caller d.origin).isSome &&
      match gateOf d.callee d.fn with
      | some g => admits g d.caller
      | none => false) = true := by
  decide

/-- Every call into a paired function starts from an open function, or
from a paired function that a call starting from an open function reaches. -/
theorem every_call_starts_in_public :
    edges.all (fun d => isOpen d.caller d.origin ||
      edges.any (fun d' => d'.callee == d.caller && d'.fn == d.origin &&
        isOpen d'.caller d'.origin)) = true := by
  decide

/-- Least privilege: every contract a paired gate admits calls that
function from some external function of its own. -/
theorem every_admission_is_exercised :
    surface.all (fun e => match e.gate with
      | .open_ => true
      | .paired ks => ks.all (fun k =>
          edges.any (fun d => d.caller == k && d.callee == e.c && d.fn == e.name))) = true := by
  decide

end Formal.Nox.Deploy

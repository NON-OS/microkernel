# Seller device enrollment: scale, cost and the changes it needs

How the registrar design scales, what it costs, and the changes it needs in the tree; part of [Seller device enrollment for the NOX market](nox-marketplace-seller-enrollment.md).

## How it scales

- **Enrollment is a protocol, with no person in the loop for each device.** It is a challenge, an EK
  certificate check and a MakeCredential round trip over the network the seller has chosen.
- **Roots update in batches.** One anchor transaction per registrar per epoch, whatever the number of
  enrollments.
- **Verification stays local.** The buyer checks the device proof against a root they already hold. Its
  cost does not grow with the number of sellers.
- **The registry has a ceiling.** `Registry::new` accepts a depth of at most `MAX_DEVICE_DEPTH`, 20
  ([`nonos-device-attest/src/registry.rs:49`](../../nonos-device-attest/src/registry.rs#L49 "MAX_DEVICE_DEPTH")). One registry therefore holds at most 2^20 devices, about a
  million, and `enroll` refuses past `1 << depth` ([`nonos-device-attest/src/registry.rs:95`](../../nonos-device-attest/src/registry.rs#L95 "enroll")). That is ample for launch. Past
  it, the fix is more registrars, which needs no change to the circuit.

## What it costs

- **Seller membership is public until the second circuit exists.** A transcript that carries EK
  certificates says which TPMs are enrolled as sellers. It says nothing about which jobs they run. An EK
  certificate can be tied to a purchase record, so being a seller is visible to a determined observer.
  Hiding membership as well needs the registrar to prove in zero knowledge that every leaf has a valid
  chain, a second circuit. The [decisions](nox-marketplace-seller-enrollment.md#decisions) make that circuit a precondition for sessions and sealed
  runs.
- **The manufacturers become roots of trust.** fTPM extraction attacks exist (published attacks on AMD
  fTPM), and a physical attacker (A3) can attack a discrete TPM bus. An attacker who extracts `s` from
  one device can forge proofs for that one device. The per-scope tag limits the damage to one seller
  identity per epoch per kind, and the bond prices it.
- **Revoking a cheating seller across scopes is impossible** without breaking anonymity, because tags in
  different scopes do not link. Within an epoch the market can refuse a tag. Across epochs, slashing the
  bond attached to the tag is the deterrent.

## Changes this needs

| Change | Where |
|---|---|
| EK certificate chain check at enrollment, against pinned manufacturer roots | the registrar tool; `tools/nsh-enrol` is the closest existing code |
| EK chain and certificate carried in each transcript entry | `nonos-device-attest` `Registry` transcript format |
| A transcript auditor anyone can run | a host tool beside `recompute` |
| Registrar roots anchored per epoch | ProofAnchor; a new anchor kind |
| Registrar bond and its slashing condition | ListingBond, or a bond type of its own |
| Receipt v2: the device proof replaces the pinned AK, with `c` bound to the sealed record and the job digests | `userland/agentproof_receipt`, `userland/capsule_prove` |

The device proof has never run on a booted image (`nonos-device-attest/README.md`, *What is not done*).
It needs a booted end-to-end run before anything here depends on it.

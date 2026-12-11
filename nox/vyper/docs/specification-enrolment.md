# Enrolment

This page specifies `NoxEnrolment`. The rules common to every contract,
and the deployment order, are in [`specification.md`](specification.md).

## NoxEnrolment

Purpose: the attestation keys a jury of bonded machines admitted, so that
`NoxMachineBond` registers machines whose keys were not known at
deployment. The keys known at deployment stay under the enrolment roots
of the bond; every key after them is admitted here, by no owner and no list.

State: requests per key leaf (candidate, fee, jury, endorsement
certificate hash, state), the number of requests per leaf, the leaf of
each open jury, `admitted`, `held`, `credit`, `totalCredit`. Immutables:
bond, jury, `juryFee`. The leaf is
`keccak256(keccak256(abi_encode(keccak256("NONOS.nox.enrol.v1"), ekHash, akX, akY)))`,
the leaf `NoxMachineBond` folds an enrolment proof from.

| Function | Caller | Effect |
|---|---|---|
| `request(ekHash, akX, akY, ekCertHash) -> bytes32` | anyone | While the bond reports enough machines for a jury (`juryReady`), for a key neither admitted nor pending, pulls `juryFee` and opens a jury of subject kind 6 on `keccak256(abi_encode(leaf, n))` for the n-th request of the key (at most 2^32). |
| `onVerdict(juryId, outcome, failed, winners)` | jury | Applies the verdict, below. |
| `withdrawCredit(to)` | credit holder | Sends all the credit of the caller. |

What a juror checks, off chain with the candidate, before voting: that the
endorsement certificate whose hash the request names chains to a pinned
TPM vendor root, and that the candidate answers `TPM2_ActivateCredential`
for a credential the juror made with `TPM2_MakeCredential` to that
endorsement key and the name of the attestation key, so that key
lives in that TPM (`userland/nsh_ek`). A contract cannot make that
challenge itself: every value it computes is public, so the answer would be.

Verdict: bit 0 (`GENUINE`) set admits the leaf for good; clear refuses
it, and the key may be asked again. Either way the fee is split equally
among the owners of the jurors who voted with the outcome and the
remainder is burned. A failed jury burns the whole fee, so asking always
costs it.

`NoxMachineBond.register` with an empty enrolment proof accepts a key
whose leaf this contract admitted; with a proof, the leaf must fold to a
root fixed at deployment. The jury takes this contract as a client because
the bond names it as its enrolment; it is no client of the bond, so it
locks, unlocks and slashes no bond.

Refusals: "too few machines", "already admitted", "pending",
"too many requests", "not jury", "unknown jury", "nothing to withdraw",
"zero address", and "not paired" at deployment.

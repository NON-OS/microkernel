# Published releases

Status: DESIGNED. This page says how a NØNOS release becomes one a bonded
machine may run, and how it stops being one.

## What a release is on chain

```
imageId = keccak256(abi.encode(IMAGE_TAG, pcrSelectHash, pcrDigest))
```

- `pcrSelectHash` is `sha256` of the `TPML_PCR_SELECTION` bytes the quote
  carries.
- `pcrDigest` is the quote digest of those PCRs.
- `sourceHash` is the signed manifest hash of the release. It is recorded in the
  event so anyone can go from an image id to the source and reproduce it.
  The contract does not interpret it.

## Which PCRs

The selection is the one the kernel quotes for AgentProof receipts:
- PCR 0, 4 and 7 as the machine found them;
- PCR 9, which carries the release kernel measurement.

See `docs/agentproof/receipt.md` and `src/security/tpm/`.

PCR 0 and 7 depend on firmware. As a result, one NØNOS release gives one
imageId per firmware and secure-boot configuration.

The release process publishes an entry for each configuration it has
reproduced. Each entry is computed by the reproducible-build tooling
(`ci-reproducible.yml`) and checked on the machine class it names.
Configurations that are not published cannot register. That is deliberate:
"must run a published NØNOS release" is enforced at the level of the
measured image.

## Publishing

`publishRelease(pcrSelectHash, pcrDigest, sourceHash)` is a timelock call.
The proposal must carry:
- the release tag;
- the manifest signature;
- the reproducible-build evidence from `docs/release-evidence/`;
- the event log that produced `pcrDigest` on a reference machine.

The delay gives anyone time to reproduce the build and object.

## Revoking

`revokeRelease(imageId)` may be called by the timelock, or by the guardian
for a security response.

Machines on a revoked release:
- become inactive at once: no new listings, claims or seats;
- keep their bonds, which stay slashable;
- can exit as normal;
- can `reattest` onto a published release.

Revocation moves no funds. A guardian who revokes wrongly costs machines
time, not NOX, and the timelock can publish the same entry again.

## History

`attestedRelease(machineId, n)` keeps every attestation a machine made. A
Statement `release` is checked against the attestation it names, never
against the current release.

As a result, revoking a release later never turns an honest past Statement
into a contradiction.

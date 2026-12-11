# Release process

How a NØNOS release is numbered, built, checked, signed and shipped, and how
a vulnerability is handled. Rows REL-1 to REL-8 in
[the release rows](../release/0.9.4/security.md).

## A release

1. Every row of the release table passed on one booted image from main
   ([0.9.4-gates.md](../release/0.9.4-gates.md)).
2. The full gate (`tools/kvm-host/gate.sh`) passes at the release commit;
   24 hours under load with no crash.
3. A second machine rebuilds the image to the same digest
   ([supply-chain.md](supply-chain.md)).
4. The release signer signs the images and the checksums. The signing is a
   manual ceremony and is never automated.
5. The release ships with: the version number, a plain-English changelog,
   the release table, the signed images and checksums, the SBOM, the source
   release, and the recorded run.

Version numbers are major.minor.patch; a patch release carries fixes only.

## A vulnerability

- Reported privately to the address in `SECURITY.md`; acknowledged within
  two days.
- Fixed on main with a test that fails before the fix.
- Shipped as a signed update through the normal update path
  ([updates.md](updates.md)).
- Published as an advisory: the affected versions, the impact measured,
  the fix, the update to take, and credit if the reporter wants it.

# Kernel attestation profile v2: a design

This page is for the release and for whoever reviews a change to the kernel
attestation proofs. It proposes v2 of the attestation point that the kernel
and bootloader gates verify, so that they meet the release soundness
target, and the order in which to move to it. It is a design: no code
implements it yet. Risk rows: SC-9 (the live gates), SC-8 (the legacy v3
profile), SC-7 (on-chain verification), in `docs/release/0.9.4/security.md`.

## Parts

- [Where the gates are today, what v2 changes, size and gas](kernel-profile-v2-design.md)
- [Moving the gates, what it touches, what is open](kernel-profile-v2-migration.md)

# Rollback protection on the Mac, without a TPM

On a PC the loader keeps the rollback floor in the TPM: each verified boot
raises it to the booted kernel signed rollback index, and a kernel below
it is refused (`docs/install/update.md`, the rollback floor). The Mac has
no TPM NØNOS may use, and its one monotonic store, the Secure Enclave
anti-replay storage, is off limits: nothing in NØNOS touches the Secure
Enclave. This page is the threat model, the options, and the two NØNOS uses:
options 1 and 2 together.

## What there is to build on

- Every signed kernel carries a rollback index under both signatures, and
  stage 1 reads it ([`kernel_check.rs:97`](../../nonos-apple-stage1/src/kernel_check.rs#L97 "rollback_index")).
- The stage itself is the custom boot object of the NONOS install. Its hash is
  in the LocalPolicy of that install, which the Secure Enclave signs (`coih`,
  in the notes of the Asahi project on the boot policy, docs/fw/boot.md).
  Changing the stage takes the recoveryOS of the install entered as 1TR and the
  the credentials of macOS administrator (`bputil`, `kmutil configure-boot`).
  So the stage is the one thing on the machine an attacker without
  physical presence and those credentials cannot replace.
- Once stage 1 loads kernels from disk (the row of the program 0), the kernel
  can change without a trip to recoveryOS. The rollback question is then
  about the kernel slots in the NONOS boot area, a raw partition
  ([`slots.rs:2`](../../nonos-apple-stage1/src/slots.rs#L2 "slots")), not about the stage.

## Who the floor is against

| Attacker | Can | Cannot |
|---|---|---|
| A. Code running as root in NØNOS | write the boot area with its kernel slots, and the NONOS volume | change the stage, enter 1TR |
| B. Code running as root in the user macOS | write the boot area, and mount and write the NONOS volume | change the stage without the credentials of the user in 1TR |
| C. Someone holding the machine, without the credentials | boot the startup options, replace the disk contents from another Mac | change the LocalPolicy |
| D. The user, with the credentials | everything | (a downgrade by the user is allowed by design) |

The floor matters against A, B and C putting back an older signed kernel
with a known hole. Against D it is not a protection and is not meant to
be.

## Options

1. **A floor compiled into the stage.** The stage refuses a kernel whose
   index is below its own constant. Raising the floor is installing a new
   stage, which `nonos-install-mac` prepares and the user completes in
   1TR. Holds against A, B and C, because the floor lives in the one
   object they cannot change. Cost: each raise is a recoveryOS trip, so
   the floor moves only at security releases, and between raises any
   signed kernel at or above it boots.
2. **A floor recorded in the boot area.** The kernel raises it once it has
   come up, and the stage only reads it ([`slots.rs:26`](../../nonos-apple-stage1/src/slots.rs#L26 "writes")). There is no secret to seal it
   with (its image is readable), so A and B can rewrite it. It catches an
   accidental downgrade and a careless attacker, nothing more.
3. **A floor in the system NVRAM.** macOS root can write NVRAM (B), and
   NØNOS writing the Apple NVRAM risks the machine boot. Not offered.
4. **The Secure Enclave anti-replay counters.** The right primitive, and
   closed: no public interface, and NØNOS never touches the Secure
   Enclave. Not offered.

## Options 1 and 2 together

Option 1 as the guarantee, with option 2 beside it as a warning: a kernel
below the recorded floor but at or above the stage is booted only on the
user word at the boot menu, and refused outright under the Hardened and
Air-Gapped profiles, as a PC without a TPM is today. A security release
that must stop an older kernel raises the floor of the stage and ships a new
stage; the installer `stage` step and the recoveryOS script are already
the way to install one.

What this leaves open: between floor raises, A and B can boot any signed
kernel at or above the floor of the stage, with the user warned at the boot
menu. Closing that needs storage only the stage can write, which the Mac
does not offer NØNOS.

## Where it is built

- Option 1: the stage refuses, with status 0x5C ([`stage/stop.rs:64`](../../nonos-apple-stage1/src/stage/stop.rs#L64 "KernelBelowFloor")), a
  kernel whose signed rollback index is below the floor it was built with,
  before the kernel proof runs ([`admitted.rs:50`](../../nonos-apple-stage1/src/admitted.rs#L50 "floor")). The floor is
  `NONOS_APPLE_ROLLBACK_FLOOR` when the stage is built (`make
  nonos-mk-apple-stage1 APPLE_ROLLBACK_FLOOR=<n>`,
  [`mk/20-build.mk:1899`](../../mk/20-build.mk#L1899 "NONOS_APPLE_ROLLBACK_FLOOR")), and the stage console says it beside the
  kernel index ([`stage/admit.rs:51`](../../nonos-apple-stage1/src/stage/admit.rs#L51 "floor")). Every build must name it: an unset or
  empty floor stops the build rather than meaning 0
  ([`build.rs:60`](../../nonos-apple-stage1/build.rs#L60 "named")), and `make nonos-mk-apple-stage1-check` proves that
  refusal each run ([`mk/20-build.mk:2033`](../../mk/20-build.mk#L2033 "NONOS_APPLE_ROLLBACK_FLOOR")).
- Option 2: the header of the boot area carries the recorded floor, the
  highest signed rollback index a kernel from the area has come up at
  ([`slots.rs:37`](../../nonos-apple-stage1/src/slots.rs#L37 "FLOOR_AT"), at byte 16 of each header copy, under the hash of
  the copy itself). The raise ([`slots_write.rs:13`](../../nonos-apple-stage1/src/slots_write.rs#L13 "raised"), tested on the
  host, which neither the stage nor the kernel calls yet) writes the header copy not being read, so a raise torn by
  power loss leaves the old header; [`below_recorded`](../../nonos-apple-stage1/src/slots.rs#L161 "below_recorded") is the test of
  the stage of an admitted kernel against it. Next, with
  the read path of the stage from the boot area: the stage says in its handoff when
  the kernel it entered is below the recorded floor, and the kernel warns
  at the boot menu, or refuses under the Hardened and Air-Gapped profiles.

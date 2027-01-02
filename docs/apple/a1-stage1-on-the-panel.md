# A1: the first stage on the MacBook Air M5 panel

Row A1 passes when the NØNOS first stage, booted by iBoot on the reference
machine, reads the machine and says what it found on the panel. This page
is the procedure for the person at the machine. The stage carries no
kernel in this run, so no signing key is involved and nothing past the
stage runs: it stops by design at status 0x50 ([`stage/stop.rs:35`](../../nonos-apple-stage1/src/stage/stop.rs#L35 "NoKernel")).

## The image

Built on the build host from a commit on main:

    make nonos-mk-apple-stage1 \
        SIGNING_KEY=<scratch seed> KERNEL_MLDSA65_PUB=<scratch .pub> \
        KERNEL_MLDSA65_KEY=<scratch .seed> ARM_KERNEL_ATTEST_ROOT_BIN=<scratch 32 bytes> \
        APPLE_ROLLBACK_FLOOR=0

The result is `target/apple-stage1/boot.bin`, entered at 0x800
([`mk/20-build.mk:1903`](../../mk/20-build.mk#L1903 "entry")). The trust anchors in it are scratch values: with no kernel carried
they are never used. Record the commit and `shasum -a 256 boot.bin` with
the run, and copy the file to a USB drive or to the Mac.

## Installing it, once

The stage is installed as the boot object of a second macOS installation,
in its own volume group, with that group alone set to Permissive Security;
the macOS installation the machine already has is not changed and stays
the default. The procedure is [install-a1-dev.md](install-a1-dev.md), which
`nonos-install-mac` and its recoveryOS script carry out. It is the only
procedure: the checks it makes before each step (the macOS group refused,
the script run only in the paired recoveryOS of NONOS) are in the
installer, not in a list of commands typed by hand.

## The run

Hold the power button until the startup options appear and choose
`NONOS`. iBoot enters the stage with the panel lit, and the stage
draws, on a black screen, top left, among other lines and in this order ([`stage/boot.rs:68`](../../nonos-apple-stage1/src/stage/boot.rs#L68 "NONOS"),
[`survey.rs:30`](../../nonos-apple-stage1/src/survey.rs#L30 "panel"), [`stage/tree.rs:54`](../../nonos-apple-stage1/src/stage/tree.rs#L54 "kernel"), [`stage/stop.rs:79`](../../nonos-apple-stage1/src/stage/stop.rs#L79 "NoKernel")):

    NONOS first stage for Apple silicon

    SoC t0x8142, RAM <base> + <MiB> MiB, AIC3 at <address>, 10 cores
    panel <width>x<height>, depth <bits>, stride <n> bytes
    random-seed <n> bytes
    USB-C port 0 as known, lists <n> of 13, windows <three of them>
    USB-C port 1 as known, lists <n> of 13, windows <three of them>
    cores started 9, checked in 9, booting core MPIDR 0x<hex>
    arena at <address>, <n> MiB
    kernel device tree written, <n> bytes
    no kernel is carried; stopped here (status 0x50)

The stage then waits with every core parked. Hold the power button to
turn the machine off.

## What the panel must show

Every line readable, with: SoC t0x8142 (the
console prints every hex value with its 0x, [`stage/boot.rs:78`](../../nonos-apple-stage1/src/stage/boot.rs#L78 "SoC")); the
RAM size, which for 24 GB is about 24,000 MiB less the region iBoot
keeps; AIC3; 10 cores; cores started and checked in both 9, the booting
core being the tenth, and that core MPIDR, whose low byte (Aff0) the
the entry of kernel reads as the boot CPU
([`start.S:52`](../../src/arch/aarch64/asm/start.S#L52 "and"));
and the final line with status 0x50. Two lines
answer what the next rows depend on: the panel depth (32 is 8 bits a
channel, 30 is 10 bits a channel; the stage hands either over and the
the console of kernel draws both), and whether iBoot
left an entropy seed in `/chosen` (the line reads `no random-seed in
/chosen` if not, [`survey.rs:45`](../../nonos-apple-stage1/src/survey.rs#L45 "random")). Any other final
line names the step that stopped, and its status is the evidence instead
([`stage/stop.rs`](../../nonos-apple-stage1/src/stage/stop.rs#L64 "KernelBelowFloor")).

Record what the panel says, as text, with the commit, the image SHA-256,
the macOS and firmware versions (`sw_vers`, and System Information System
Firmware Version), and the date.

## Removing it

In macOS, run `sudo target/release/nonos-install-mac uninstall`, as under
"Removing it" in [install-a1-dev.md](install-a1-dev.md); it removes the
recorded `NONOS` volume group alone
([`flow_uninstall.rs:15`](../../tools/nonos-install-mac/src/flow_uninstall.rs#L15 "uninstall")). The default installation keeps
its own Full Security throughout and is untouched.

# A1: the first stage on the MacBook Air M5 panel

Row A1 passes when the NØNOS first stage, booted by iBoot on the reference
machine, reads the machine and says what it found on the panel. This page
is the procedure for the person at the machine. The stage carries no
kernel in this run, so no signing key is involved and nothing past the
stage runs: it stops by design at status 0x50.

## The image

Built on the build host from a commit on main:

    make nonos-mk-apple-stage1 \
        SIGNING_KEY=<scratch seed> KERNEL_MLDSA65_PUB=<scratch .pub> \
        KERNEL_MLDSA65_KEY=<scratch .seed> ARM_KERNEL_ATTEST_ROOT_BIN=<scratch 32 bytes> \
        APPLE_ROLLBACK_FLOOR=0

The result is `target/apple-stage1/boot.bin`, about 154 KiB, entered at
0x800. The trust anchors in it are scratch values: with no kernel carried
they are never used. Record the commit and `shasum -a 256 boot.bin` with
the run, and copy the file to a USB drive or to the Mac.

## Installing it, once

The stage is installed as the boot object of a second macOS installation,
in its own volume group, with that group alone set to Permissive Security;
the macOS installation the machine already has is not changed and stays
the default. The procedure is [install-a1-dev.md](install-a1-dev.md), which
`nonos-install-mac` and its recoveryOS script carry out. It is the only
procedure: the checks it makes before each step (the group of macOS refused,
the script run only in the paired recoveryOS of NONOS) are in the
installer, not in a list of commands typed by hand.

## The run

Hold the power button until the startup options appear and choose
`NONOS`. iBoot enters the stage with the panel lit, and the stage
draws, on a black screen, top left:

    NONOS first stage for Apple silicon

    SoC t0x8142, RAM <base> + <MiB> MiB, AIC3 at <address>, 10 cores
    panel <width>x<height>, depth <bits>, stride <n> bytes
    random-seed <n> bytes
    cores started 9, checked in 9, booting core MPIDR 0x<hex>
    arena at <address>, <n> MiB
    kernel device tree written, <n> bytes
    no kernel is carried; stopped here (status 0x50)

The stage then waits with every core parked. Hold the power button to
turn the machine off.

## What the photograph must show

The whole panel, sharp enough to read every line, with: SoC t0x8142 (the
console prints every hex value with its 0x); the
RAM size, which for 24 GB is about 24,000 MiB less the region iBoot
keeps; AIC3; 10 cores; cores started and checked in both 9, the booting
core being the tenth, and the MPIDR of that core, whose low byte (Aff0) the
the entry of kernel reads as the boot CPU (`src/arch/aarch64/asm/start.S`);
and the final line with status 0x50. Two lines
answer what the next rows depend on: the depth of the panel (32 is 8 bits a
channel, 30 is 10 bits a channel; the stage hands either over and the
the console of kernel draws both), and whether iBoot
left an entropy seed in `/chosen` (the line reads `no random-seed in
/chosen` if not). The M5 has no RNDR instruction, so the kernel boot
rule needs that seed, handed over as those of the firmware, to start. Any other final
line names the step that stopped, and its status is the evidence instead.

File the photograph with the commit, the SHA-256 of the image, the macOS and
firmware versions (`sw_vers`, and System Information System Firmware
Version), and the date.

## Removing it

In macOS, delete the `NONOS` volume group in Disk Utility. The default
installation keeps its own Full Security throughout and is untouched.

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

The lab run installs it with `nonos-install-mac`, step by step in
[install-a1-dev.md](install-a1-dev.md). The manual steps below are what the
installer and its recoveryOS script do.

The stage is installed as the boot object of a second macOS installation,
in its own volume group, with that group alone set to Permissive Security.
The macOS installation the machine already has is not changed and stays
the default. This is the supported path of Apple for a custom kernel; nothing
here has been done on an M5 before, so the output of each step is worth a
photograph.

1. In macOS, in Disk Utility, add an APFS volume named `NONOS` to the
   the container of internal disk (about 40 GB is enough for macOS).
2. Shut down. Hold the power button until "Loading startup options"
   appears, open Options, choose Reinstall macOS, and install macOS onto
   `NONOS`. Finish its setup with a local administrator account; the next
   step asks for the password of that account.
3. Shut down, hold the power button again, open Options, and choose
   Utilities, Terminal. Find the volume group of `NONOS`:

       diskutil apfs listVolumeGroups

   Note its group UUID, then lower the security of that group only:

       bputil -nc -v <NONOS group UUID>

   When asked, choose the `NONOS` installation and give its
   the password of the administrator.
4. In the same Terminal, register the stage as that installation boot
   object (with the USB drive plugged in, it is under `/Volumes`):

       kmutil configure-boot -c /Volumes/<drive>/boot.bin --raw \
           --entry-point 2048 --lowest-virtual-address 0 -v /Volumes/NONOS

5. Restart. macOS still starts by default.

## The run

Hold the power button until the startup options appear and choose
`NONOS`. iBoot enters the stage with the panel lit, and the stage
draws, on a black screen, top left:

    NONOS first stage for Apple silicon

    SoC t8142, RAM <base> + <MiB> MiB, AIC3 at <address>, 10 cores
    panel <width>x<height>, depth <bits>, stride <n> bytes
    random-seed <n> bytes
    cores started 9, checked in 9
    arena at <address>, <n> MiB
    kernel device tree written, <n> bytes
    no kernel is carried; stopped here (status 0x50)

The stage then waits with every core parked. Hold the power button to
turn the machine off.

## What the photograph must show

The whole panel, sharp enough to read every line, with: SoC t8142; the
RAM size, which for 24 GB is about 24,000 MiB less the region iBoot
keeps; AIC3; 10 cores; cores started and checked in both 9, the booting
core being the tenth; and the final line with status 0x50. Two lines
answer what the next rows depend on: the depth of the panel (30 means 10 bits a
channel, which the console of the kernel does not yet draw), and whether iBoot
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

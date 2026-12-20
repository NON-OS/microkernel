# nonos-apple-stage1

The NONOS first stage for Apple silicon: the boot object iBoot loads from a
NONOS volume beside macOS and enters at EL2 with the MMU off. It is to read
the Apple device tree iBoot hands it, write the flattened device tree the
NONOS kernel reads, verify the signed kernel carried with it and enter it.

It is a raw image linked at 0 (`link.ld`): the EL2 vector table fills its
first 2 KiB, entry 0 doubling as the reset path of every other core (RVBAR,
which iBoot locks to the first byte of the image), and the booting core enters
0x800 in. Installed from recoveryOS as the Asahi installer installs m1n1,
for one volume group only, leaving the security of macOS as it is:

    bputil -nc -v <volume group>
    kmutil configure-boot -c boot.bin --raw --entry-point 2048 \
        --lowest-virtual-address 0 -v <system volume>

`make nonos-mk-apple-stage1` builds `target/apple-stage1/boot.bin`, for
`aarch64-unknown-none-softfloat`: strict alignment, since with the MMU off
every access is Device memory and an unaligned one faults, and no FP or SIMD
register anywhere, so nothing traps however iBoot left CPTR_EL2. The ML-DSA
C is built the same way (`nonos-mldsa65`, general registers only).

The stage admits a kernel on the trust anchors the aarch64 UEFI loader is
built with, made by the loader `build_trust.rs` (`build.rs`), and
always as a production loader: the Ed25519 key (`NONOS_TRUST_ANCHOR_PUBKEY`,
or the seed at `NONOS_SIGNING_KEY`), the ML-DSA-65 public key
(`NONOS_MLDSA65_PUBKEY`) and an aarch64 kernel enrolled root
(`NONOS_KERNEL_ATTEST_ROOT`, never zero). make passes them as it does to
the loader, the root as `ARM_KERNEL_ATTEST_ROOT_BIN`; without one the build
stops.

## Parts

- [What it does so far: the modules, from the entry to the kernel handoff](docs/modules.md)
- [What it does not do yet, and how it is checked under QEMU](docs/checks.md)

Nothing here has run on an Apple machine.

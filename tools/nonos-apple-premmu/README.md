# nonos-apple-premmu

What the aarch64 kernel runs before its MMU is on, checked from the built
ELF. With SCTLR_EL1.M clear every access is Device memory, and an Apple
core refuses there what QEMU allows: an exclusive or LSE atomic faults
(DFSC 0x35), DC ZVA is undefined, an SMC or HVC with nothing above stops
the core. On the M5 each of these stopped a boot with nothing on screen.

    python3 -I tools/nonos-apple-premmu/nonos_apple_premmu.py \
        target/aarch64-nonos/release/nonos-kernel \
        --accept tools/nonos-apple-premmu/accept.txt

It walks every path from `_start` with llvm-objdump, assuming M clear, and
tracks the known bits of each register, so a branch on the M bit (the
guard in `arch/aarch64/boot_cell.rs`) follows only its MMU-off side. A
path ends at an SCTLR write that may set M. Where a state is seen too
often it widens to the join of the states seen, keeping the bits they
agree on. What it cannot prove it reports; `accept.txt` names the paths
the Apple stage never takes, each with its reason. Exit 0 with no failing
finding, 1 with any, 2 on a usage or tool error.

`make nonos-mk-apple-kernel-check` runs it on every kernel it builds.

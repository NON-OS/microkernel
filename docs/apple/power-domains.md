# Power domains of the M5

A device of an Apple chip sits in power domains that the power manager,
`/arm-io/pmgr`, switches. This page covers what the kernel prints about the
domains of the devices drivers will need. It reads each register once and
writes none, so what iBoot left powered stays as it is.

## From the Apple tree to the kernel

The stage reads for six devices: MTP, two USB controllers with their PHYs, and
PCIe ([`adt_power.rs:27`](../../nonos-apple-stage1/src/adt_power.rs#L27 "DEVICES")). A device names its domains in `clock-gates`, and the
stage follows each to every parent above it ([`adt_power.rs:104`](../../nonos-apple-stage1/src/adt_power.rs#L104 "parent in")).

The `devices` table of the power manager is read in the layout m1n1 reads
(pmgr.c, AsahiLinux/m1n1 at e7183b6): 48 bytes an entry, with short or long
ids ([`adt_power_table.rs:43`](../../nonos-apple-stage1/src/adt_power_table.rs#L43 "short")) and the register placed through `ps-regs` or `ps-groups`
([`adt_power_table.rs:65`](../../nonos-apple-stage1/src/adt_power_table.rs#L65 "ps-groups")). A register must lie on a word inside the window its
block names ([`adt_power_table.rs:33`](../../nonos-apple-stage1/src/adt_power_table.rs#L33 "size")). An id that no entry has, or that two have, names
no domain ([`adt_power_table.rs:86`](../../nonos-apple-stage1/src/adt_power_table.rs#L86 "with.next")).

The kernel tree gets a node for each register, with the device and the domain
by name ([`kernel_tree_power.rs:53`](../../nonos-apple-stage1/src/kernel_tree_power.rs#L53 "nonos,domain")). The kernel reads the nodes whole or not at
all ([`read.rs:40`](../../src/arch/fdt/find/power/read.rs#L40 "find")), and the boot maps each register as device memory
([`boot_devices.rs:64`](../../src/arch/aarch64/mmu/boot_devices.rs#L64 "power.domains")).

## What the boot prints

One line for each domain that has a register ([`power_report.rs:49`](../../src/arch/aarch64/apple/power_report.rs#L49 "[PMGR]")):

```
[PMGR] <device> <domain> on <register value>
[PMGR] <device> <domain> off <register value>
[PMGR] <device> not in the tree
```

- **on**: the domain is in the on state, or on is asked for and the hardware
  gates it by itself ([`power_state.rs:30`](../../src/arch/aarch64/apple/power_state.rs#L30 "AUTO_ENABLE != 0")).
- **off**: any other state, a clock gated by software included.
- **not in the tree**: the device is not there, names no domain, or names
  only domains without a register. Such a device cannot be switched here.

A device whose domains read wrongly says what was wrong instead
([`kernel_tree_power.rs:30`](../../nonos-apple-stage1/src/kernel_tree_power.rs#L30 "bad table")), and the others keep their lines.

The register bits are those of Linux `pmgr-pwrstate.c` (AsahiLinux/linux at
8488d50).

## What is not known yet

- Nothing here has run on the M5. The layout was compared by hand with the
  stock Apple tree of that machine, where MTP names no domain.
- No domain is switched. That comes with the first driver that needs it.
- Only the first die is read, which is all an M5 has.

## Check it yourself

```
cargo test --manifest-path userland/apple_proofs/Cargo.toml power_state
cargo test --manifest-path userland/apple_stage1_proofs/Cargo.toml adt_power
cargo test --manifest-path userland/fdt_proofs/Cargo.toml power
```

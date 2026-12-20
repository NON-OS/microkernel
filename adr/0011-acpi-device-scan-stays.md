# ADR 0011: the ACPI device scan stays in ring 0

**Status:** proposed, 2026-12-20. Design only: this record changes no code. It answers whether the touchpad AML scanner and the device lookup can move to `capsule_acpi`, and finds that they cannot without the kernel trusting the answer.

How to read it. A sentence about the tree cites the file and line it rests on, on main at 98138219d. A sentence marked "proposed" describes code that does not exist.

## Context

The AML interpreter already runs in `capsule_acpi`; the kernel keeps the static boot tables. What remains in ring 0 under `src/arch/x86_64/acpi/aml` is a bounded resource extractor ([`src/arch/x86_64/acpi/aml/mod.rs:17`](../src/arch/x86_64/acpi/aml/mod.rs#L17 "Bounded")) that never executes AML ([`:22`](../src/arch/x86_64/acpi/aml/mod.rs#L22 "never executes")). The test for a real move: after it, the kernel trusts no answer of the moved code to enforce any property.

## What the code does today

1. **The broker registers devices from the scan.** The devices the namespace describes and PCI does not enumerate are registered by the broker from this reader ([`src/arch/acpi_devices.rs:19`](../src/arch/acpi_devices.rs#L19 "broker registers")).
2. **The scan names MMIO windows.** Each LPSS I2C controller found becomes a platform device record with its MMIO base ([`src/hardware/broker/acpi_i2c/register.rs:44`](../src/hardware/broker/acpi_i2c/register.rs#L44 "device_record")); each GPIO community window comes from the controller the scan found ([`src/hardware/broker/acpi_gpio/register.rs:41`](../src/hardware/broker/acpi_gpio/register.rs#L41 "community_window")).
3. **The scan names interrupts.** A HID device record carries the GpioInt pin or the GSI of an Interrupt resource ([`src/hardware/broker/acpi_i2c/hid_record.rs:61`](../src/hardware/broker/acpi_i2c/hid_record.rs#L61 "irq_source")), and the IRQ bind takes the record value as the only legal one ([`src/hardware/broker/irq/riscv64/bind.rs:63`](../src/hardware/broker/irq/riscv64/bind.rs#L63 "only legal value"); on x86_64 the INTx bind reads it from the device, [`src/hardware/broker/irq/bind/intx.rs:42`](../src/hardware/broker/irq/bind/intx.rs#L42 "intx_view")).
4. **Power.** The ACPI power code left in ring 0 is the final register write, S5 through PM1 control or the hardware-reduced sleep register ([`src/arch/x86_64/acpi/power_sleep.rs:17`](../src/arch/x86_64/acpi/power_sleep.rs#L17 "shutdown")). The policy runs in `capsule_power`.

## Decision

Proposed:

1. **The device scan does not move.** Its answers are MMIO windows and interrupt lines the broker grants. In a capsule, a wrong or hostile answer would make the kernel hand a driver a window or a line that does not belong to the device, which is the trust the move must remove. The kernel would still trust the verdict, so the move gains nothing.
2. **It is shrunk and proved in place instead.** `acpi_aml_proofs` already mounts the extractor files; the unit adds a fuzz target for the `_CRS` and `_HID` readers, and merges the two `_HID` matchers (`aml/controller/hid_match.rs`, `aml/gpio_enumerate/hid_match.rs`) if one proof holds both.
3. **Power stays as it is.** The register write is the kernel half; the policy is already in ring 3. Battery and any other power system call belong to ADR 0012.
4. **What could leave later.** A kernel check of each window against a source the kernel owns (a PCI BAR, or a firmware range no RAM and no other device holds) would make the scan answer untrusted. That check is broker policy, agreed with the driver owners, and is designed with the broker split, not here.

## Limits

- No ring-0 line leaves with this record.
- The descriptive fields of a HID record (slave address, descriptor register, speed) do not grant anything and could come from `capsule_acpi`; they come out of the same scan that names the windows, so splitting them would add code, not remove it.

## Check it yourself

- `grep -rn 'aml' userland/acpi_aml_proofs/src` lists what the proof crate mounts.
- `cargo test --manifest-path userland/acpi_aml_proofs/Cargo.toml`.
- Any change from item 2: every shipped kernel profile, `bash nonos-ci/local-checks.sh origin/main`, `python3 tools/nonos-tcb` down or equal, a booted run on Nil with the touchpad found.

# Extraction holes: what each one is and what closes it

A hole is a function Aeneas named in its translation but whose body, in whole
or in part, it could not translate and wrote as `sorry`. A hole counts in no
tier of the scoreboard, and no theorem over it closes: the axiom check
rejects `sorryAx`. The list is `proof-holes.txt` beside this page, held by
`tools/ratchets/proof_holes.py`, and may only shrink. This page explains
every entry in it, in the same order.

## What closes a hole

- **Aeneas support.** The Rust is fine; Aeneas does not yet translate the
  construct: string literals and `&'static str` values, `core::fmt`
  formatting, slice patterns, and a borrow taken into an element of an
  array of enums. These close when Aeneas gains the construct, or when the
  function is rewritten around it.
- **Subsystem rewrite.** A closure, an iterator chain or a `&'static`
  slice literal, each of which an index loop or an owned array expresses
  without changing behaviour. Once the subsystem makes the change and the
  module is regenerated, the hole closes and the ratchet shrinks.
- **Trusted, stated.** the job of the function is something Lean cannot model
  from the translation: inline assembly and model-specific registers, raw
  pointers and volatile writes, linker-provided symbols, a function
  pointer, an atomic or a mutable global. These stay holes. Each is part of
  the trusted base, listed here so that no claim leans on it unawares.

Totals: 21 trusted and stated, 20 awaiting Aeneas support, 15 awaiting a
subsystem rewrite. `program_this_cpu` and `setup_star` appear twice because two
modules include them.

## The holes

| Function | Source | Construct | Closed by |
|---|---|---|---|
| `arch.aarch64.acpi.sdev_entry.entry.closure_1` | `src/arch/aarch64/acpi/sdev_entry.rs:49` | closure | subsystem rewrite |
| `arch.x86_64.acpi.devices.i2c.walk.devices` | `src/arch/x86_64/acpi/devices/i2c/walk.rs:79` | closure | subsystem rewrite |
| `arch.x86_64.acpi.parser.other.dmar_ioapic_source.source_id` | `src/arch/x86_64/acpi/parser/other/dmar_ioapic_source.rs:25` | closure, iterator | subsystem rewrite |
| `arch.x86_64.acpi.parser.other.dmar_walk.walk_structures` | `src/arch/x86_64/acpi/parser/other/dmar_walk.rs:43` | iterator | subsystem rewrite |
| `arch.x86_64.acpi.tables.rsdp_extended.RsdpExtended.validate_extended_checksum` | `src/arch/x86_64/acpi/tables/rsdp_extended.rs:64` | raw pointer | trusted, stated |
| `arch.x86_64.cpu.xstate.record_boot` | `src/arch/x86_64/cpu/xstate.rs:39` | asm | trusted, stated |
| `arch.x86_64.syscall.manager.init.init` | `src/arch/x86_64/syscall/manager/init.rs:31` | asm, static | trusted, stated |
| `arch.x86_64.syscall.manager.init.init_ap` | `src/arch/x86_64/syscall/manager/init.rs:44` | asm, static | trusted, stated |
| `arch.x86_64.syscall.manager.program.program_this_cpu` | `src/arch/x86_64/syscall/manager/program.rs:24` | asm, static | trusted, stated |
| `arch.x86_64.syscall.msr_star.setup_star` | `src/arch/x86_64/syscall/msr_star.rs:39` | asm, static | trusted, stated |
| `arch.x86_64.syscall.manager.program.program_this_cpu` | `src/arch/x86_64/syscall/manager/program.rs:24` | asm, static | trusted, stated |
| `arch.x86_64.syscall.msr_star.setup_star` | `src/arch/x86_64/syscall/msr_star.rs:39` | asm, static | trusted, stated |
| `capabilities.bits.bits_to_caps` | `src/capabilities/bits.rs:69` | static slice | subsystem rewrite |
| `capabilities.types.defs.Capability.all` | `src/capabilities/types/table.rs:35` | static slice | subsystem rewrite |
| `capabilities.token.signing_key.set_signing_key` | `src/capabilities/token/signing_key.rs:21` | static | trusted, stated |
| `crypto.hash.sha3.keccak.keccak_f` | `src/crypto/hash/sha3/keccak.rs:24` | iterator | subsystem rewrite |
| `crypto.util.argon2.fill.fill_all` | `src/crypto/util/argon2/fill.rs:30` | iterator | subsystem rewrite |
| `drivers.pci.constants.helpers.class_name` | `src/drivers/pci/constants/helpers.rs:26` | string | Aeneas support |
| `drivers.pci.types.class_code.ClassCode.name` | `src/drivers/pci/types/class_code.rs:32` | string | Aeneas support |
| `drivers.pci.types.device.PciDevice.Insts.CoreFmtDisplay.fmt` | `src/drivers/pci/types/device.rs:59` | fmt | Aeneas support |
| `elf.errors.types.strings.ElfError.as_str` | `src/elf/errors/types/strings.rs:20` | string | Aeneas support |
| `fs.blockfs.reclaim.runs.gaps` | `src/fs/blockfs/reclaim/runs.rs:55` | iterator | subsystem rewrite |
| `hardware.boot_census.rule.Class.name` | `src/hardware/boot_census/rule.rs:54` | string | Aeneas support |
| `hardware.boot_census.rule.Count.Insts.CoreCmpPartialEqCount.eq` | `src/hardware/boot_census/rule.rs:122` | string | Aeneas support |
| `hardware.boot_census.rule.Count.Insts.CoreFmtDebug.fmt` | `src/hardware/boot_census/rule.rs:122` | fmt | Aeneas support |
| `hardware.boot_census.rule.Facts.Insts.CoreFmtDebug.fmt` | `src/hardware/boot_census/rule.rs:140` | fmt | Aeneas support |
| `hardware.boot_census.rule.Seen.Insts.CoreCmpPartialEqSeen.eq` | `src/hardware/boot_census/rule.rs:71` | string | Aeneas support |
| `hardware.boot_census.rule.Seen.Insts.CoreFmtDebug.fmt` | `src/hardware/boot_census/rule.rs:71` | fmt | Aeneas support |
| `hardware.boot_census.rule.Seen.why` | `src/hardware/boot_census/rule.rs:89` | string | Aeneas support |
| `hardware.boot_census.rule.Seen.word` | `src/hardware/boot_census/rule.rs:80` | string | Aeneas support |
| `hardware.boot_census.rule.Tally.of` | `src/hardware/boot_census/rule.rs:240` | iterator | subsystem rewrite |
| `hardware.boot_census.rule.battery` | `src/hardware/boot_census/rule.rs:179` | string | Aeneas support |
| `hardware.boot_census.rule.rows` | `src/hardware/boot_census/rule.rs:200` | string | Aeneas support |
| `hardware.broker.acpi.cpu_store.thermal_limit.set` | `src/hardware/broker/acpi/thermal_limit.rs:33` | static, atomic | trusted, stated |
| `hardware.broker.acpi.table_measure.digest` | `src/hardware/broker/acpi/table_measure.rs:62` | iterator | subsystem rewrite |
| `hardware.broker.confine.port_only.blocked_by.closure_2` | `src/hardware/broker/confine/port_only.rs:70` | closure | subsystem rewrite |
| `interrupts.timer.hooks.clear_tick_hook` | `src/interrupts/timer/hooks.rs:33` | static | trusted, stated |
| `interrupts.timer.hooks.invoke_hook` | `src/interrupts/timer/hooks.rs:39` | fn pointer | trusted, stated |
| `log.backend.ram_buffer.RamBufferBackend.get_entries` | `src/log/backend/ram_buffer.rs:33` | borrow into an array element | Aeneas support |
| `log.backend.ram_buffer.RamBufferBackend.get_recent` | `src/log/backend/ram_buffer.rs:46` | borrow into an array element | Aeneas support |
| `log.backend.ram_buffer.RamBufferBackend.wipe` | `src/log/backend/ram_buffer.rs:71` | raw pointer | trusted, stated |
| `memory.layout.manager.state.kernel_end` | `src/memory/layout/manager/state.rs:92` | linker static | trusted, stated |
| `memory.layout.manager.state.kernel_sections` | `src/memory/layout/manager/state.rs:47` | linker static | trusted, stated |
| `memory.layout.manager.state.kernel_start` | `src/memory/layout/manager/state.rs:88` | linker static | trusted, stated |
| `process.core.inbox_name.InboxName.as_str` | `src/process/core/inbox_name.rs:54` | string | Aeneas support |
| `security.market_capsule.client.linux_policy_wire.parse` | `src/security/market_capsule/client/linux_policy_wire.rs:48` | slice patterns | Aeneas support |
| `smp.ticket.TicketMutex.served.closure` | `src/smp/ticket.rs:89` | closure, atomic | trusted, stated |
| `smp.ticket.TicketMutex.try_lock.closure` | `src/smp/ticket.rs:89` | closure, atomic | trusted, stated |
| `smp.ticket_guard.TicketGuard.Insts.CoreOpsDerefDeref.deref` | `src/smp/ticket_guard.rs:42` | raw pointer | trusted, stated |
| `smp.ticket_guard.TicketGuard.Insts.CoreOpsDerefDerefMut.deref_mut` | `src/smp/ticket_guard.rs:49` | raw pointer | trusted, stated |
| `smp.types.Stage.as_str` | `src/smp/types.rs:118` | string | Aeneas support |
| `sys.policy.hostname.names_clear.clear` | `src/sys/policy/hostname/names_clear.rs:23` | raw pointer | trusted, stated |
| `syscall.microkernel.app_launch_rule.admit_launch.closure` | `src/syscall/microkernel/app_launch_rule.rs:36` | closure | subsystem rewrite |
| `userspace.capsule_linux.terminal.tier.package` | `src/userspace/capsule_linux/terminal/tier.rs:72` | string | Aeneas support |
| `userspace.capsule_linux.terminal.tier.parse` | `src/userspace/capsule_linux/terminal/tier.rs:53` | iterator | subsystem rewrite |
| `userspace.capsule_linux.terminal.tier.parse.closure_2` | `src/userspace/capsule_linux/terminal/tier.rs:67` | closure, string | subsystem rewrite |

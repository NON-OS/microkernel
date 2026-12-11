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

Totals: 21 trusted and stated, 12 awaiting Aeneas support, none awaiting a
subsystem rewrite. `program_this_cpu` and `setup_star` appear twice because two
modules include them.

The derived `Debug`, `PartialEq` and `Eq` impls of the census `Census`,
`Count` and `Facts` are left out of the extraction (the `exclude` map in
modules.json): no kernel code compares or prints them, so their bodies
were holes nothing read, and an excluded impl yields no body and no axiom.

`table_measure::digest` left the hole list when its loop moved into a
function of its own, `feed`, with the hasher borrowed: Aeneas could not
find a fixed point for the loop with `blake3::Hasher::update` returned
reference live in `digest` frame.

`app_launch_rule::admit_launch` left the hole list translated. Its closure
became an index loop (5e1393ccb5), and Aeneas stops with an internal error
(`Interp.ml`, line 609) on a `&str` read inside a loop body with a branch;
the same read in a function that recurses instead of looping translates.
The search over the SERVES pairs is now `served`, which recurses at most
the length of the compile-time SERVES table. The smallest crate that shows
the error:

```rust
pub fn any_eq(l: &[&str], x: &str) -> bool {
    let mut i = 0;
    let mut found = false;
    while i < l.len() {
        if l[i] == x {
            found = true;
        }
        i += 1;
    }
    found
}
```

`RamBufferBackend::get_entries` and `get_recent` left the hole list
translated. Each bound a reference into an element of the entry array
(`if let Some(ref entry) = self.buf[idx]`), which Aeneas could not
translate; both now read the element through `at`, which returns a copy,
and `get_recent` stops with a flag instead of `break`, which Aeneas could
not join. The entries returned, and their order, are the same.

## Not extracted

A function that was a hole and that no module extracts any more is not a
closed hole: nothing about it is proved. It is listed here until a module
extracts it again.

| Function | Source | Why |
|---|---|---|
| `smp::cpu_stage::Stage::as_str` | `src/smp/cpu_stage.rs:40` | fd0039bd60 moved it out of `smp/types.rs`; no module extracts `cpu_stage.rs` |

`Capability::all`, a borrow of a constant slice, left the hole list without
being translated: `bits_to_caps` walks the 64 bits through `from_bit` now,
so no extracted module reaches `all` and nothing about it is proved.

## The holes

| Function | Source | Construct | Closed by |
|---|---|---|---|
| `arch.x86_64.acpi.tables.rsdp_extended.RsdpExtended.validate_extended_checksum` | `src/arch/x86_64/acpi/tables/rsdp_extended.rs:64` | raw pointer | trusted, stated |
| `arch.x86_64.cpu.xstate.record_boot` | `src/arch/x86_64/cpu/xstate.rs:39` | asm | trusted, stated |
| `arch.x86_64.syscall.manager.init.init` | `src/arch/x86_64/syscall/manager/init.rs:31` | asm, static | trusted, stated |
| `arch.x86_64.syscall.manager.init.init_ap` | `src/arch/x86_64/syscall/manager/init.rs:44` | asm, static | trusted, stated |
| `arch.x86_64.syscall.manager.program.program_this_cpu` | `src/arch/x86_64/syscall/manager/program.rs:24` | asm, static | trusted, stated |
| `arch.x86_64.syscall.msr_star.setup_star` | `src/arch/x86_64/syscall/msr_star.rs:39` | asm, static | trusted, stated |
| `arch.x86_64.syscall.manager.program.program_this_cpu` | `src/arch/x86_64/syscall/manager/program.rs:24` | asm, static | trusted, stated |
| `arch.x86_64.syscall.msr_star.setup_star` | `src/arch/x86_64/syscall/msr_star.rs:39` | asm, static | trusted, stated |
| `capabilities.token.signing_key.set_signing_key` | `src/capabilities/token/signing_key.rs:21` | static | trusted, stated |
| `drivers.pci.constants.helpers.class_name` | `src/drivers/pci/constants/helpers.rs:26` | string | Aeneas support |
| `drivers.pci.types.class_code.ClassCode.name` | `src/drivers/pci/types/class_code.rs:32` | string | Aeneas support |
| `drivers.pci.types.device.PciDevice.Insts.CoreFmtDisplay.fmt` | `src/drivers/pci/types/device.rs:59` | fmt | Aeneas support |
| `elf.errors.types.strings.ElfError.as_str` | `src/elf/errors/types/strings.rs:20` | string | Aeneas support |
| `hardware.boot_census.rule.Class.name` | `src/hardware/boot_census/rule.rs:54` | string | Aeneas support |
| `hardware.boot_census.rule.Seen.word` | `src/hardware/boot_census/rule.rs:80` | string | Aeneas support |
| `hardware.boot_census.rule.battery` | `src/hardware/boot_census/rule.rs:192` | string | Aeneas support |
| `hardware.boot_census.rule.census` | `src/hardware/boot_census/rule.rs:215` | string | Aeneas support |
| `hardware.boot_census.rule.census.closure_1` | `src/hardware/boot_census/rule.rs:215` | closure, string | Aeneas support |
| `hardware.broker.acpi.cpu_store.thermal_limit.set` | `src/hardware/broker/acpi/thermal_limit.rs:33` | static, atomic | trusted, stated |
| `interrupts.timer.hooks.clear_tick_hook` | `src/interrupts/timer/hooks.rs:33` | static | trusted, stated |
| `interrupts.timer.hooks.invoke_hook` | `src/interrupts/timer/hooks.rs:39` | fn pointer | trusted, stated |
| `log.backend.ram_buffer.RamBufferBackend.wipe` | `src/log/backend/ram_buffer.rs:71` | raw pointer | trusted, stated |
| `memory.layout.manager.state.kernel_end` | `src/memory/layout/manager/state.rs:92` | linker static | trusted, stated |
| `memory.layout.manager.state.kernel_sections` | `src/memory/layout/manager/state.rs:47` | linker static | trusted, stated |
| `memory.layout.manager.state.kernel_start` | `src/memory/layout/manager/state.rs:88` | linker static | trusted, stated |
| `process.core.inbox_name.InboxName.as_str` | `src/process/core/inbox_name.rs:54` | string | Aeneas support |
| `smp.ticket.TicketMutex.served.closure` | `src/smp/ticket.rs:89` | closure, atomic | trusted, stated |
| `smp.ticket.TicketMutex.try_lock.closure` | `src/smp/ticket.rs:89` | closure, atomic | trusted, stated |
| `smp.ticket_guard.TicketGuard.Insts.CoreOpsDerefDeref.deref` | `src/smp/ticket_guard.rs:42` | raw pointer | trusted, stated |
| `smp.ticket_guard.TicketGuard.Insts.CoreOpsDerefDerefMut.deref_mut` | `src/smp/ticket_guard.rs:49` | raw pointer | trusted, stated |
| `sys.policy.hostname.names_clear.clear` | `src/sys/policy/hostname/names_clear.rs:23` | raw pointer | trusted, stated |
| `userspace.capsule_linux.terminal.tier.package` | `src/userspace/capsule_linux/terminal/tier.rs:72` | string | Aeneas support |
| `userspace.capsule_linux.terminal.tier.parse` | `src/userspace/capsule_linux/terminal/tier.rs:53` | static slice | Aeneas support |

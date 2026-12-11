# Extraction holes: what each one is and what closes it

A hole is a function Aeneas named in its translation but whose body, in whole
or in part, it could not translate and wrote as `sorry`. A hole counts in no
tier of the scoreboard, and no theorem over it closes: the axiom check
rejects `sorryAx`. The list is `proof-holes.txt` beside this page, held by
`tools/ratchets/proof_holes.py`, and may only shrink. This page explains
every entry in it, in the same order.

## What closes a hole

- **Aeneas support.** The Rust is fine; Aeneas does not translate the
  construct: string literals and `&'static str` values, `core::fmt`
  formatting, slice patterns, and a borrow taken into an element of an
  array of enums. A function rewritten around the construct, or an
  Aeneas that translates it, closes the hole.
- **Subsystem rewrite.** A closure, an iterator chain or a `&'static`
  slice literal, each of which an index loop or an owned array expresses
  without changing behaviour. The change and the module
  regeneration close the hole, and the ratchet shrinks.
- **Trusted, stated.** the job of the function is something Lean cannot model
  from the translation: inline assembly and model-specific registers, raw
  pointers and volatile writes, linker-provided symbols, a function
  pointer, an atomic or a mutable global. These stay holes. Each is part of
  the trusted base, listed here so that no claim leans on it unawares.

Totals: 21 trusted and stated, 0 awaiting Aeneas support, none awaiting a
subsystem rewrite. `program_this_cpu` and `setup_star` appear twice because two
modules include them.

The derived `Debug`, `PartialEq` and `Eq` impls of the census `Census`,
`Count` and `Facts` are left out of the extraction (the `exclude` map in
modules.json): no kernel code compares or prints them, and an excluded impl
yields no body and no axiom.

Aeneas stops with an internal error (`Interp.ml`, line 609) on a `&str`
read inside a loop body with a branch, and translates the same read in a
function that recurses instead. `app_launch_rule::served` recurses for that
reason, at most the length of the compile-time SERVES table. The smallest
crate that shows the error:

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

Two other limits shape translated code. A reference bound into an element
of an array of enums does not translate, so `RamBufferBackend` reads an
entry through `at`, which returns a copy; a `break` out of a loop that
pushes does not join, so `get_recent` stops with a flag. A loop that holds
a reference returned by an external `&mut` method has no fixed point, so
`table_measure::digest` hashes in a function of its own, `feed`. A match
on a `&'static str` does not translate, so the boot census rule keeps no
text: the reason of a row is a `Why` code, and the reason of the device table
stays in its `Count` for `why_text` to print. Inside `census` the
branches of the state of the battery, the thermal row and the display row did
not join (`Interp.ml`, line 609), so each is a function of its own:
`charge`, `thermal`, `display`. A table of borrowed slices is
unimplemented, so the tier words of the terminal are NUL-padded byte arrays
read by value, and `tier::find` recurses over them, at most twenty deep,
as `served` does.

## Not extracted

A function that no module extracts is not a closed hole: nothing about it
is proved. These are the kernel functions with a body Aeneas cannot
translate that no module includes.

| Function | Source | Why |
|---|---|---|
| `capabilities::types::Capability::all` | `src/capabilities/types/table.rs` | borrow of a constant slice; `bits_to_caps` walks the 64 bits through `from_bit`, so no module reaches it |
| `drivers::pci::types::class_display::class_name` | `src/drivers/pci/types/class_display.rs:29` | string; display only, the extracted `ClassCode` carries the class code it names |
| `drivers::pci::types::device_display` `PciDevice` Display `fmt` | `src/drivers/pci/types/device_display.rs:26` | fmt; display only, outside `device.rs` |
| `hardware::boot_census::rule_words::class_name` | `src/hardware/boot_census/rule_words.rs:23` | string; display only, the census row carries its `Class` |
| `hardware::boot_census::rule_words::seen_word` | `src/hardware/boot_census/rule_words.rs:39` | string; display only, the census row carries its `Seen` |
| `hardware::boot_census::rule_words::why_text` | `src/hardware/boot_census/rule_words.rs:50` | string; display only, the census carries each row `Why` |
| `userspace::capsule_linux::terminal::tier_words::package` | `src/userspace/capsule_linux/terminal/tier_words.rs:37` | `format!`; display only, `tier::parse` returns the index it names |
| `userspace::capsule_linux::terminal::tier_words::argv` | `src/userspace/capsule_linux/terminal/tier_words.rs:32` | calls `package`; builds the run request from the index |

A display-only function holds the text for a code an extracted type
carries, in a file of its own that no module includes, so the extracted
file holds no string or `core::fmt`. The text of each one is checked against
the match it replaced by a host test in the proofs crate that mounts it.
`device.rs` reaches no `core::fmt` this way, so `PciAddress` and
`ClassCode` Display are not in its module either.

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
| `hardware.broker.acpi.cpu_store.thermal_limit.set` | `src/hardware/broker/acpi/thermal_limit.rs:33` | static, atomic | trusted, stated |
| `interrupts.timer.hooks.clear_tick_hook` | `src/interrupts/timer/hooks.rs:33` | static | trusted, stated |
| `interrupts.timer.hooks.invoke_hook` | `src/interrupts/timer/hooks.rs:39` | fn pointer | trusted, stated |
| `log.backend.ram_buffer.RamBufferBackend.wipe` | `src/log/backend/ram_buffer.rs:71` | raw pointer | trusted, stated |
| `memory.layout.manager.state.kernel_end` | `src/memory/layout/manager/state.rs:92` | linker static | trusted, stated |
| `memory.layout.manager.state.kernel_sections` | `src/memory/layout/manager/state.rs:47` | linker static | trusted, stated |
| `memory.layout.manager.state.kernel_start` | `src/memory/layout/manager/state.rs:88` | linker static | trusted, stated |
| `smp.ticket.TicketMutex.served.closure` | `src/smp/ticket.rs:89` | closure, atomic | trusted, stated |
| `smp.ticket.TicketMutex.try_lock.closure` | `src/smp/ticket.rs:89` | closure, atomic | trusted, stated |
| `smp.ticket_guard.TicketGuard.Insts.CoreOpsDerefDeref.deref` | `src/smp/ticket_guard.rs:42` | raw pointer | trusted, stated |
| `smp.ticket_guard.TicketGuard.Insts.CoreOpsDerefDerefMut.deref_mut` | `src/smp/ticket_guard.rs:49` | raw pointer | trusted, stated |
| `sys.policy.hostname.names_clear.clear` | `src/sys/policy/hostname/names_clear.rs:23` | raw pointer | trusted, stated |

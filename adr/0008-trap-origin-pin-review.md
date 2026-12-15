# ADR 0008: the security review, its findings and the conditions

Part of [ADR 0008](0008-trap-origin-pin.md), status accepted with conditions, design only.

The security review of the proposed record accepted it with conditions. No blocker was found: the table is bound by the measurement every form already takes, read from the buffer that was measured, validated against the bytes of an executable segment, and checked before the number of a call is decoded. Five major findings were on the cost of the check, the placement of the table in an image that is not position independent, the third native entry on riscv64, the threat model the record claimed, and planted reverts for the kernel wiring. Seven minor ones were on definitions, ordering and test cases.

The implementation must meet every condition below. Each is listed with where the pages now meet it.

## Major conditions and where they are met

**MAJOR-1. The check costs no lookup more than today.** The review found that `handle` reads only the pid of the CPU, that the process block is a locked read, a linear scan and an `Arc` clone, and that `Capability::resolve` already pays that once a call. Met: the main page, item 7 of what the code does today and Decision 4; the [trust](0008-trap-origin-pin-trust.md) page, Cost: one lookup at the entry, handed through `contract::dispatch` to `resolve` in place of its own; the table a write-once `Arc<[u64]>` read without a lock; no process block counts as no origin. The per-CPU pointer was weighed and not taken, for the lifetime rule it needs. The `syscall` probe of the terminal bench is run again on units 3 and 4 ([tests](0008-trap-origin-pin-tests.md), booted run).

**MAJOR-2. The table moves as the segments move.** The loader moves segments to the base plus their link address but returns `e_entry` unmoved for an image that is not position independent. Met: Decision 3 and the [trust](0008-trap-origin-pin-trust.md) page, Load: the rule of the segment, and a note in such an image refused; the host tests of that refusal and of a segment at a link address other than 0, and two planted reverts ([tests](0008-trap-origin-pin-tests.md)); the mismatch of entry and segments is an open bug on the [plan](0008-trap-origin-pin-plan.md).

**MAJOR-3. riscv64 is a third native entry.** Met: the main page names it (item 1) and Decision 9 chooses to check `sepc` in `dispatch_ecall`, with one verdict at all three entries. The check has no riscv64 port, so no riscv64 program has a table and a riscv64 release kernel starts no native program until one exists; there is no place scan there to keep. The open question of the plan is now the port of the check.

**MAJOR-4. The threat model is stated as it is.** Met: the Why of the main page and the opening of the threats on the [trust](0008-trap-origin-pin-trust.md) page: the pin is a rule of the ABI and a cut in gadgets, no trap from bytes inside an instruction, from data or from code of the program itself; against a hostile program it adds nothing to which calls are reachable, since a pinned site takes the registers it is given; the capability table and the manifest kill stay the boundary, as ADR 0006 says. The rows on stray bytes, on a signer listing a trap of the program, and on a program with no note say so.

**MAJOR-5. Planted reverts hold the kernel wiring.** Met on the [tests](0008-trap-origin-pin-tests.md) page: a source-order test of the entries, the thread start and `empty_guest`, and reverts for the check removed or placed after the decode or the guest redirect, `empty_guest` setting no `Guest`, the thread copy after `PROCESS_TABLE.add`, a release kernel taking a program with no table, the 0x80 gate back at ring 3, and a second write to `trap_origin`, each naming the host test or booted case that catches it.

## Minor conditions and where they are met

1. **One x86_64 address.** The `0f 05` pair, the end of the instruction minus 2, with a wrapping subtract, for the `pins` step, the loader and the tests: [trust](0008-trap-origin-pin-trust.md), What it holds and At each trap; the tests of an rcx of 0 and 1 and their revert.
2. **Unit 6 waits for unit 5**, and the check drops the place scan only in a run that also writes `--pins`; the order note of the [plan](0008-trap-origin-pin-plan.md) says unit 3 is the first that can refuse an image.
3. **The guest mark refuses native numbers itself**, EPERM, whether or not the registry row a supervisor teardown drops is still there: [trust](0008-trap-origin-pin-trust.md), the verdict; unit 3 of the plan; the host test and its revert.
4. **No 32-bit way in.** `IA32_SYSENTER_CS` written 0 at boot, CSTAR pointed at a stub that ends the process, and no compatibility code segment, which the main page shows from the GDT: Decision 7, unit 4 of the plan, the threats row of other ways in.
5. **The unloaded x86_64 table** is deleted or its user gates closed in unit 4, with a static check that no IDT builder opens a gate to ring 3: unit 4 of the plan.
6. **One buffer, one corpus.** The loader reads the note only from the measured kernel buffer ([trust](0008-trap-origin-pin-trust.md), Load); one corpus of note shapes is read by the host model, the `pins` step and the seal test ([tests](0008-trap-origin-pin-tests.md)).
7. **More booted cases.** `icebp`, aarch64 `svc #1` and `brk` at an unpinned site, a far jump to a missing compatibility selector, and a prefixed `syscall`: cases 7 to 10 of the booted run ([tests](0008-trap-origin-pin-tests.md)).

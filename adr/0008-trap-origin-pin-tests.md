# ADR 0008, tests: the host models, the planted reverts, the check, the booted run

Part of [ADR 0008](0008-trap-origin-pin.md), status accepted with conditions, design only ([review](0008-trap-origin-pin-review.md)). Every test, file and line on this page is proposed unless it cites the tree. The units are those of the [plan](0008-trap-origin-pin-plan.md).

## The host model of the kernel rules (unit 3)

The rules are pure files with no kernel type, as the rules of MkMprotect are ([`src/syscall/microkernel/memory/protect_rule.rs:17-19`](../src/syscall/microkernel/memory/protect_rule.rs#L17-L19 "host proof crate")): in a new directory `pins` of `src/elf`, `note.rs` (find and read the note from the file bytes) and `table.rs` (validate, move by the base, `holds`), and `pin_rule.rs` of `src/syscall` (the verdict from the origin, the kind of kernel and the address). A new directory `userland/kernel_proofs/src/trap_pin` mounts the three by `#[path]`, as `mprotect_rule` mounts its files ([`userland/kernel_proofs/src/mprotect_rule/mod.rs:25-26`](../userland/kernel_proofs/src/mprotect_rule/mod.rs#L25-L26 "relro_trim")), and holds the tests below. The note shapes are one corpus, a directory `corpus` of that crate with each shape as file bytes and the verdict it must get; the host model, the test of the `pins` step and the test of the release seal each read every file of it, so the three readers cannot drift.

- **The note, each shape.** None; one; two; another owner or type; a machine other than the header; a count past `PIN_MAX`; a count the size does not hold; a size past the section; a section past the file; `e_shnum` or `e_shentsize` that wrap; an empty table, which is refused, since every checked program traps; a note in an image that is not position independent, refused; a `NONOS` note of another name size (5, 7 or 8) or in a section aligned to 8, refused, also beside a good one; a pin note beside a section of notes aligned to 8, taken, and to 16, refused; two PT_LOADs on one page, or two PF_X ones within a page, refused; extended numbering (e_phnum PN_XNUM, e_shstrndx SHN_XINDEX, no e_shnum with a table, section 0 not empty) and a PT_LOAD with more file bytes than memory, refused.
- **The table, each entry.** Not ascending; repeated; in a segment that does not run; in its `p_memsz` past `p_filesz`; ending past the segment by one byte; bytes not the trap; on aarch64 not a multiple of 4; a base that overflows with the address; a position independent image whose executable segment has a link address other than 0, whose table must move to the base plus that address, the rule of the segment, and not by the rule of the entry. Each refused, and the entry one byte inside each bound taken.
- **The search.** `holds` against a linear scan on every table of up to 64 entries drawn from a fixed seed, and at the first, last, one before and one after every entry; the x86_64 address from rcx, the aarch64 one from elr and the riscv64 one from sepc, each off by one either way, refused; an rcx of 0 and of 1, whose subtract wraps, held by no table.
- **The verdict, every case.** `Pinned` hit and miss, `Guest`, neither, each on a release and a development kernel: five of the eight go on; a `Pinned` miss ends on both kernels, and neither origin ends on a release kernel. No process block is neither. A native number from a `Guest` is EPERM with no registry row.
- **The wiring, in source order.** A test reads `entry.rs`, `svc.rs` and the riscv64 `syscall.rs` and holds the verdict call before the first `SyscallNumber::from_u64` and before `redirect`; reads `thread_spawn.rs` and holds the copy of `trap_origin` before `PROCESS_TABLE.add`; reads `spawn_guest.rs` and holds the write of `Guest` before the guest is returned; and holds that nothing but the loader path and `empty_guest` writes `trap_origin`.
- **Inheritance on a model table.** A thread made from a pinned process is pinned with the same table, one made from a guest is a guest, and a second write to the origin is refused and changes nothing.

## Planted reverts (unit 3 and 4)

A new `trap-pin.json` in `verification/host_mutants`, in the form of the others ([`verification/host_mutants/linux-pump.json`](../verification/host_mutants/linux-pump.json)), each revert with the test that catches it:

| Revert | Caught by |
|---|---|
| the ascending test takes equal entries | a repeated entry is refused |
| the segment bound uses `p_memsz` | an entry in the bss is refused |
| the bound is `<` where the instruction needs its last byte inside | an instruction ending one byte past the segment is refused |
| the bytes are not compared | a table naming a `nop` is refused |
| aarch64 alignment dropped | an entry at 2 mod 4 is refused |
| the base added without a check | a base that overflows is refused |
| rcx minus 2 read as rcx | the address of the trap itself is held |
| elr minus 4 read as elr | as above, for aarch64 |
| the search returns the insert point as a hit | every miss between two entries ends |
| neither origin goes on under a release kernel | neither on release ends |
| a guest is checked against an empty table | a guest goes on |
| the thread copy drops the origin | a pinned thread is pinned |
| two notes take the first | two notes are refused |
| a note in an image that is not position independent is taken | that note is refused |
| the table moved by the rule of the entry | the segment at a link address other than 0 |
| the subtract of rcx checked, not wrapping | an rcx of 0 and of 1 |
| the check removed from `handle`, `svc::dispatch` or `dispatch_ecall`, or put after the decode or the guest redirect ([`entry.rs:57`](../src/arch/x86_64/syscall/manager/entry.rs#L57 "redirect")) | the source-order test; booted cases 2 and 8 |
| `empty_guest` sets no `Guest` | the source-order test |
| the thread copy after `PROCESS_TABLE.add` ([`thread_spawn.rs:91`](../src/process/core/table/thread_spawn.rs#L91 "PROCESS_TABLE")) | the source-order test; booted case 5 |
| a release kernel takes a program with no table | the verdict test of neither on release; the release start of the booted run |
| the 0x80 gate back at ring 3 | the static check of the IDT builders; booted case 6 |
| a second write to `trap_origin` taken | the write-once test of the model |
| `Guest` refused only through the registry row | a guest with no row is EPERM |

## The check (units 1, 2, 6)

`test_native_pins.py` in `tools/nonos_llvm`, beside the tests of the native check that exist ([`tools/nonos_llvm/test_native_names.py`](../tools/nonos_llvm/test_native_names.py)):

- the table of a hello program is the set of addresses where the disassembly prints a held `syscall` or `svc`, and only those;
- each trap that refuses a program today (`traps.c`, built by the driver, [`tools/nonos_native_check/traps.c:24`](../tools/nonos_native_check/traps.c#L24 "own_gate")) is refused as before, so none reaches a table;
- after the strip and the note, every address reads the trap encoding; a note added before the strip, a file changed after the note, and an address moved by one are each refused by the `pins` step;
- the same for `--traps` (the Go proof list) and `--dev` (the probe of cc-test);
- each trap held from its label, and each attack of the earlier reviews kept with the verdict it gets now. Refused, no table written: a section marked to run, added past the segments where llvm-objdump prints a held `syscall` inside an instruction, with `--traps` and with the C library; code read from elsewhere with other code of the same lengths, and a section read at another offset of its segment; a section past its segment, also behind e_shnum 0; with `--traps`, a listed label inside an instruction of size 0 or of no type, a label of no symbol, a syscall after a byte decoded as `<unknown>`, and a trap the code from its label reads inside another instruction; a table used on a file whose mapped bytes changed, or on another program (`test_native_pins_held.py`, `test_native_pins_decode.py`, `test_native_pins_layout.py`);
- taken, where the earlier rule refused, as no pin comes from bytes outside a held function and a call made there ends: syscall bytes in `.rodata` of a segment that runs, a section of data over code, code cut short of a syscall no section covers, a segment that ends in a prefix, zero padding the decode carries into the next section, each with the pins of the held functions alone; and, as a program gains nothing from a held copy beyond the set of pinned addresses, a copy of `__set_thread_area` inside a `movabs` and after a lone 0x66 at the end of a section, each pinned at its own trap; a function a `--traps` list names, placed inside another instruction with its size, pinned there; and `pins` given a table with one more pin, a table only `program` writes;
- the layouts of real toolchains, taken with the right pins: a Go program, its headers and notes in the segment that runs, zero padding and data behind a `jmp`, on x86_64 and on aarch64 with no `$x` symbol; OpenSSL constants and a string in `.text`; `lock cmpxchg`; on aarch64 a `svc #0` word in a literal pool, never pinned, and `svc #1`, a section of no symbol over the pool and a `svc #0` word at 2 mod 4 under a listed function refused (`test_native_pins_layout.py`, `test_native_pins_arm.py`);
- what the loader reads beside the code: a PT_DYNAMIC or a DT_RELA table past its PT_LOAD file bytes refused, and with `--traps` a label that no function symbol of its own name carries, a section over a function of another name, refused (`test_native_pins_loader.py`);
- unit 6: a program with a place in its own code is taken with the place counted, and a function that traps outside the library is still refused.

The release seal is held by a test in `tools/nonos_dev_image_tests` that seals a release set with one capsule whose note is removed, and stops before any capsule is signed, naming it.

## The booted run (units 4 and 5)

On a development image of the `selftest` profile, x86_64 and aarch64 under QEMU, the attack capsule tries each case in a process of its own, as it tries the calls outside its manifest ([`userland/capsule_attack/src/gate.rs`](../userland/capsule_attack/src/gate.rs)), and the suite pairs each with the kernel line ([`nonos-ci/attack_suite/gates.py:28`](../nonos-ci/attack_suite/gates.py#L28 "KILL")), judged by a `[PIN-KILL]` pattern beside it:

1. a call through the library trap: answered, no line;
2. a `syscall` (`svc #0`) of its own, in a function no list names: `[PIN-KILL]` at that offset, exit status 159 (128 and SIGSYS, 31);
3. a jump to the second byte of `movl $0x90c3050f,%ecx` (x86_64): `[PIN-KILL]`;
4. a jump into the middle of a library instruction holding trap bytes: `[PIN-KILL]`;
5. a thread that does case 2: the thread ends its group, as a fault does;
6. `int $0x80`, `int3` and `int $4`: each ends by `#GP`, with the fault line of the kernel;
7. on aarch64, `hvc #0`: ends as an undefined instruction; `svc #1` and `brk #0` at an unpinned site: `[PIN-KILL]` for the first, the debug exception line for the second;
8. a prefixed `syscall` of its own (`66 0f 05`): `[PIN-KILL]` at the offset of its `0f 05` pair;
9. `icebp` (`f1`): the `#DB` line of the kernel, and no call made;
10. a far jump to selector `0x33`, a compatibility code segment that does not exist: `#GP` and the fault line.

Then the same image with a program that carries no note, started by the local form: it runs, with one `[PIN] unpinned` line. On a release image the same start is refused, ENOEXEC, and every capsule the image ships starts with a `pins=` count on its spawn line, which shows every release capsule carries a table. The `syscall` probe of the terminal bench runs before and after unit 4, and the median it reports is recorded on the implementation commits of units 3 and 4: the median may not rise past the cost of the search, since the process block is looked up once, as today.

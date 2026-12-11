# Real-world firmware replay corpus

Tier 2 of the hardware evidence (`docs/arcology/release-0.9.4.md`): real
machines' ACPI tables fed to the decoders of NØNOS on a host, so the parser
meets laptops' and servers' firmware without the machine.

## Source and licence

| What | Where | Licence |
|---|---|---|
| ACPI tables of 662 machines, as acpidump wrote them | [github.com/linuxhw/ACPI](https://github.com/linuxhw/ACPI) at commit `d6d30c6ef6f45506567f25a302c64f009d8f5f4e` (5 January 2025), collected by the Linux Hardware Project (linux-hardware.org) from its users' `hw-probe -dump-acpi` uploads | CC BY 4.0 |
| The same machines' PCI functions, from `lspci -vvnn` | [github.com/linuxhw/LsPCI](https://github.com/linuxhw/LsPCI) at commit `716d5be960ffcac591ebb3309361bdce17cf6079` (7 January 2025), filed under the same hardware ids. The first report of each machine in path order is used. | CC BY 4.0 |

Every table is read back from acpidump text output byte for byte by
`tools/acpi_corpus`. A dump that cannot be read back exactly is refused by
name, never patched. Only DSDT, SSDT, APIC (MADT), FACP (FADT), MCFG, DMAR
and IVRS are kept. The license and product-key tables (SLIC, MSDM) and the
rest stay in the source.

Eleven machines' tables are committed under
`userland/acpi_replay_proofs/corpus`, with their source paths in
`manifest.tsv` and the attribution in `NOTICE`, so `cargo test` replays real
firmware without the network. `nonos-ci/acpi-replay.sh` fetches the pinned
commit and replays every machine.

## What is replayed, and how

The replay is the `userland/acpi_replay_proofs` crate. It mounts these kernel
files by `#[path]`, the way the proof crates do, so it runs the shipping
source:

| Table | Kernel code fed | Cut and gate, as the parser of the kernel applies them |
|---|---|---|
| FADT | `hw/fadt_decode.rs` `decode_fadt` | cut to 1024 bytes (`parser/fadt.rs`) |
| MADT | `parser/madt/walk.rs` `structures` | cut to `MAX_TABLE_BYTES` |
| MCFG | `parser/other/mcfg_decode.rs` `windows` | cut to `MAX_TABLE_BYTES` |
| DMAR | `dmar_walk.rs` `walk_structures`, `dmar_parse.rs` `parse_drhd`, `dmar_rmrr.rs` `parse_rmrr`, `dmar_andd.rs` `parse_andd` | dropped on a bad checksum |
| IVRS | `ivrs_walk.rs` `walk`, `ivhd_scope.rs` `spans` | dropped on a bad checksum, cut to 64 KiB |
| DSDT, SSDTs | `nonos_aml`: `Machine::load_table` for each block, DSDT first, as `capsule_acpi/src/boot/load.rs` loads them | the header of the interpreter, checksum and order checks |

The MADT per-structure readers take raw pointers. What keeps them inside
the table is `structures`, so that is what is replayed.

The host of the interpreter has no hardware behind it. Every region read is
refused, every write is declined, and no table is admitted at run time. The
FACS Global Lock is a word that no firmware contends for. Load-time code that
needs an answer from the machine meets the same refusal the capsule gives a
region it holds no grant for. A table taken here can still meet different
answers on its machine.

The default budgets (`ExecLimits::DEFAULT`) are the ones every DSDT loads
under. A first run of the replay stopped 319 DSDTs with `aml-budget`. The
cause was the replay host, not the budget. Its Global Lock answered every take
with the new word, which by the `Host` contract means the take was lost, so
each `Lock` field waited out the time budget. With the word kept as a
compare-and-swap, every DSDT loads at the same limits.

`examples/budget_census.rs` gives both figures from one run, loading each
DSDT alone under the old answer (`src/lost_take.rs`) and under the kept word.
The command is
`cargo run --release --example budget_census -- target/acpi-corpus`, run in
`userland/acpi_replay_proofs` on the corpus `nonos-ci/acpi-replay.sh` makes.
On this branch at the commit that adds the example, it printed: 662 DSDTs, 319
stop at the budget under the old answer and 0 under the kept word.
`tests/lock_word.rs` pins the same pair on the ASRock H170 Pro4S DSDT in the
committed subset.

Then every prefix of every fixed table goes to its decoder as a slice of
exactly that many bytes, while the length field of the header still claims the
whole table. A decoder that trusted the field over the slice would read past
the end and panic. In the tests, the SSDTs of up to 4 KiB in the committed
subset are also cut at every byte, with the length and checksum made to agree,
so the grammar of the interpreter meets every short body.

## Result

The run was `nonos-ci/acpi-replay.sh` on the branch `arcology/w8-hardware`,
on a 4-CPU x86_64 Linux runner, 4 December 2026, with the `nonos_aml` fix
for HW-T2-002:

- 662 machines, 11,923 tables. 11,916 were taken and 7 were refused, each by
  name. **0 panicked.** (Before that fix, 11,913 and 10.)
- 516,202 prefixes of fixed tables. **0 panicked.**

The gate is that nothing panics or reads out of bounds, and that every
refusal is named. It holds on this corpus. These are the refusals:

| Machine (linuxhw path) | Table | Refusal | What it is |
|---|---|---|---|
| All In One/Dell/Inspiron/Inspiron One 2310/5F83FBD970E4 | SSDT 2 | `aml-checksum` | the bytes of the table do not sum to zero. acpidump warned of the same thing on that machine. |
| Desktop/ASRock/H170/H170 Pro4S/418B3B8D51D7 | SSDT 5 | `aml-misplaced` | Opcode 0x08 (Name) at 0x2C7, inside a package. The firmware `LPSS` package claims 995 bytes but its 16 entries end after 531, so its length runs over the `Name (TPSS …)` after it. The firmware is outside the grammar: HW-T2-001. |
| Desktop/ASRock/Z170/Z170 Extreme4/FBF904E4434D | SSDT 5 | `aml-misplaced` | The same, at 0x2C7. HW-T2-001. |
| Desktop/ASUSTek Computer/Z170/Z170-A/8251618FD9B2 | SSDT 2 | `aml-misplaced` | The same, at 0x2C7. HW-T2-001. |
| Notebook/ASUSTek Computer/G752/G752VL/FC552E246162 | SSDT 5 | `aml-misplaced` | The same, at 0x2C7. HW-T2-001. |
| Notebook/ASUSTek Computer/GL752/GL752VW/DC7E16B401CB | SSDT 6 | `aml-misplaced` | The same, at 0x2C7. HW-T2-001. |
| Notebook/Dell/Inspiron/Inspiron 5759/E5739F64CFE9 | SSDT 5 | `aml-misplaced` | The same, at 0x2C7. HW-T2-001. |

A refused SSDT adds nothing to the namespace, and the rest still load
(`capsule_acpi` `load_rule`).

Three more SSDTs were refused before the fix: SSDTs 9 and 23 of the ASUS TUF
Gaming A16 FA607PV, and SSDT 11 of the ROG Strix G713PV. They define
`Name (ASMI, 0xB2)` and then use `ASMI` as an `OperationRegion` offset,
while their DSDT has a one-argument method of the same name at the root. The
parser counted a call arguments only from methods, so it read `ASMI` as the
method and took the length of the region as its argument. That was a `nonos_aml`
defect, HW-T2-002 in [failures.md](failures.md), and it is fixed. The six
SSDTs left under HW-T2-001 are firmware outside the grammar.

## The device matcher

Each PCI function class, subclass, programming interface and vendor and
device ids go to the matcher of the kernel: `classify_family`
(`src/hardware/inventory/classify.rs`), then `family_driver` (`driver.rs`),
each mounted by `#[path]`. A function no driver claims is named by why it is
unclaimed. Either the classifier knows no family for it (`no-family`), or its
family has no driver (`family-without-driver`, which covers bridges, for
example). Only ids are taken from a report. `classify_device`, which also
reads BARs, is not replayed.

This says which driver the kernel would start for the ids of a machine. It does
not say the driver serves the part. That is for tier 3 to show.

Result on the same run, for 662 machines and 19,467 PCI functions: **0
panicked**. 5,631 functions matched a driver. 10,610 were
`family-without-driver` and 3,226 were `no-family`. lspci itself lost the ids
of 30 functions in these reports: 24 names cut short with "...", and 6 lines
with a pcilib error spliced in. Those functions are set aside by name in
`pci-refused.tsv`.

| Controller | Machines with one | Machines where at least one matched a driver |
|---|---|---|
| Storage (class 01) | 644 | 602 |
| Network (class 02) | 651 | 571 |
| Display (class 03) | 661 | 363 |

The most common families with no driver are discrete AMD and NVIDIA display
controllers (394 functions of class 0300 under `family-without-driver`). The
most common functions with no family are Ethernet controllers the classifier
does not know (129 functions of class 0200).

`tests/matcher.rs` runs the committed machines' 491 functions. It also runs
every class, subclass and interface byte for each vendor those machines
carry, more than 100 million inputs, with no panic.

## Not covered yet

- **`-acpitable` under QEMU.** Booting the image with a corpus SSDT added
  through QEMU `-acpitable` has not been run yet.
- **Real hardware answers.** the host of the replay refuses every region access.
  How firmware behaves with real answers is tier 3 to show.

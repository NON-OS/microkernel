# Real-world firmware replay corpus

Tier 2 of the hardware evidence (`docs/arcology/release-0.9.4.md`): real
machines' ACPI tables fed to the decoders of NØNOS on a host, so the parser
meets laptops' and servers' firmware without the machine.

## Source and licence

| What | Where | Licence |
|---|---|---|
| ACPI tables of 662 machines, as acpidump wrote them | [github.com/linuxhw/ACPI](https://github.com/linuxhw/ACPI) at commit `d6d30c6ef6f45506567f25a302c64f009d8f5f4e` (5 January 2025), collected by the Linux Hardware Project (linux-hardware.org) from its users' `hw-probe -dump-acpi` uploads | CC BY 4.0 |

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

Then every prefix of every fixed table goes to its decoder as a slice of
exactly that many bytes, while the length field of the header still claims the
whole table. A decoder that trusted the field over the slice would read past
the end and panic. In the tests, the SSDTs of up to 4 KiB in the committed
subset are also cut at every byte, with the length and checksum made to agree,
so the grammar of the interpreter meets every short body.

## Result

The run was `nonos-ci/acpi-replay.sh` on the branch `arcology/w8-hardware`,
on a 4-CPU x86_64 Linux runner, 3 December 2026:

- 662 machines, 11,923 tables. 11,913 were taken and 10 were refused, each by
  name. **0 panicked.**
- 516,202 prefixes of fixed tables. **0 panicked.**

The gate is that nothing panics or reads out of bounds, and that every
refusal is named. It holds on this corpus. These are the refusals:

| Machine (linuxhw path) | Table | Refusal | What it is |
|---|---|---|---|
| All In One/Dell/Inspiron/Inspiron One 2310/5F83FBD970E4 | SSDT 2 | `aml-checksum` | the bytes of the table do not sum to zero. acpidump warned of the same thing on that machine. |
| Desktop/ASRock/H170/H170 Pro4S/418B3B8D51D7 | SSDT 5 | `aml-misplaced` | Opcode 0x08 (Name) at 0x2C7, where the parser does not allow it. Open: HW-T2-001. |
| Desktop/ASRock/Z170/Z170 Extreme4/FBF904E4434D | SSDT 5 | `aml-misplaced` | The same, at 0x2C7. HW-T2-001. |
| Desktop/ASUSTek Computer/Z170/Z170-A/8251618FD9B2 | SSDT 2 | `aml-misplaced` | The same, at 0x2C7. HW-T2-001. |
| Notebook/ASUSTek Computer/G752/G752VL/FC552E246162 | SSDT 5 | `aml-misplaced` | The same, at 0x2C7. HW-T2-001. |
| Notebook/ASUSTek Computer/GL752/GL752VW/DC7E16B401CB | SSDT 6 | `aml-misplaced` | The same, at 0x2C7. HW-T2-001. |
| Notebook/Dell/Inspiron/Inspiron 5759/E5739F64CFE9 | SSDT 5 | `aml-misplaced` | The same, at 0x2C7. HW-T2-001. |
| Notebook/ASUSTek Computer/ASUS/ASUS TUF Gaming A16 FA607PV_FA607PV/FC0103F0D68C | SSDT 9, SSDT 23 | `aml-misplaced` | Opcode 0x5B81 (Field) at 0x5A0. Open: HW-T2-002. |
| Notebook/ASUSTek Computer/ROG/ROG Strix G713PV_G713PV/C8C1B7132C05 | SSDT 11 | `aml-misplaced` | The same, at 0x5D6. HW-T2-002. |

A refused SSDT adds nothing to the namespace, and the rest still load
(`capsule_acpi` `load_rule`). [failures.md](failures.md) tracks whether the
two `aml-misplaced` patterns are firmware outside the grammar or a gap in
`nonos_aml`.

## Not covered yet

- **PCI ID lists against the device matcher.** No per-machine PCI list has
  been gathered with a clear licence yet. Until one is, the matcher is not
  part of this corpus.
- **`-acpitable` under QEMU.** Booting the image with a corpus SSDT added
  through QEMU `-acpitable` has not been run yet.
- **Real hardware answers.** the host of the replay refuses every region access.
  How firmware behaves with real answers is tier 3 to show.

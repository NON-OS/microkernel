# Firmware replay corpus: results and the device matcher

What the replay found, how devices are matched, and what the corpus does not cover yet.

## Result

The run was `nonos-ci/acpi-replay.sh` on a 4-CPU x86_64 Linux runner,
4 December 2026, with the `nonos_aml` fixes for HW-T2-002 and HW-T2-001:

- 662 machines, 11,923 tables. 11,922 were taken and 1 was refused, by
  name. **0 panicked.** (Before both fixes, 11,913 and 10. After the
  HW-T2-002 fix only, 11,916 and 7.)
- 516,202 prefixes of fixed tables. **0 panicked.**

The gate is that nothing panics or reads out of bounds, and that every
refusal is named. It holds on this corpus. This is the refusal:

| Machine (linuxhw path) | Table | Refusal | What it is |
|---|---|---|---|
| All In One/Dell/Inspiron/Inspiron One 2310/5F83FBD970E4 | SSDT 2 | `aml-checksum` ([`userland/acpi_replay_proofs/src/aml.rs:99`](../../userland/acpi_replay_proofs/src/aml.rs#L99 "Checksum")) | the bytes of the table do not sum to zero. acpidump warned of the same thing on that machine. |

A refused SSDT adds nothing to the namespace, and the rest still load
([`capsule_acpi load_rule.rs:36`](../../userland/capsule_acpi/src/boot/load_rule.rs#L36 "after_refusal")). The six Skylake processor-power SSDTs of
HW-T2-001, refused before, now load: their over-long `LPSS` package ends
after its 16 declared entries, and the `TPSS` after it is read whole. The
ASRock H170 Pro4S table is the regression fixture
([`skylake_lpss.rs:31`](../../userland/acpi_replay_proofs/tests/skylake_lpss.rs#L31 "the_over_long_lpss_loads_and_the_tpss_after_it_too")).

Three more SSDTs were refused before the fix: SSDTs 9 and 23 of the ASUS TUF
Gaming A16 FA607PV, and SSDT 11 of the ROG Strix G713PV. They define
`Name (ASMI, 0xB2)` and then use `ASMI` as the offset of an `OperationRegion`,
while their DSDT has a one-argument method of the same name at the root. The
parser counted the arguments of a call only from methods, so it read `ASMI` as the
method and took the length of the region as its argument. That was a `nonos_aml`
defect, HW-T2-002 in [failures.md](failures.md), and it is fixed. The six
SSDTs left under HW-T2-001 are firmware outside the grammar.

## The device matcher

Each PCI function class, subclass, programming interface and vendor and
device ids go to the kernel matcher: `classify_family`
([`src/hardware/inventory/classify.rs:25`](../../src/hardware/inventory/classify.rs#L25 "classify_family")), then `family_driver` ([`src/hardware/inventory/driver.rs:22`](../../src/hardware/inventory/driver.rs#L22 "family_driver")),
each mounted by `#[path]` ([`pci.rs:53-54`](../../userland/acpi_replay_proofs/src/pci.rs#L53-L54 "classify_family")). A function no driver claims is named by why it is
unclaimed. Either the classifier knows no family for it (`no-family`), or its
family has no driver (`family-without-driver`, which covers bridges, for
example) ([`pci.rs:58-59`](../../userland/acpi_replay_proofs/src/pci.rs#L58-L59 "Refused")). Only ids are taken from a report. `classify_device` ([`src/hardware/inventory/classify_device.rs:37`](../../src/hardware/inventory/classify_device.rs#L37 "classify_device")), which also
reads BARs, is not replayed.

This says which driver the kernel would start for a machine ids. It does
not say the driver serves the part. That is for tier 3 to show.

Result on the same run, for 662 machines and 19,467 PCI functions: **0
panicked**. 5,631 functions matched a driver. 10,610 were
`family-without-driver` and 3,226 were `no-family`. lspci itself lost the ids
of 30 functions in these reports: 24 names cut short with "...", and 6 lines
with a pcilib error spliced in. Those functions are set aside by name in
`pci-refused.tsv` ([`tools/acpi_corpus/pci.py:64`](../../tools/acpi_corpus/pci.py#L64 "refused")).

| Controller | Machines with one | Machines where at least one matched a driver |
|---|---|---|
| Storage (class 01) | 644 | 602 |
| Network (class 02) | 651 | 571 |
| Display (class 03) | 661 | 363 |

The most common families with no driver are discrete AMD and NVIDIA display
controllers (394 functions of class 0300 under `family-without-driver`). The
most common functions with no family are Ethernet controllers the classifier
does not know (129 functions of class 0200).

`tests/matcher.rs` runs the 491 functions of the committed machines, one per row of [`corpus/pci.tsv`](../../userland/acpi_replay_proofs/corpus/pci.tsv) ([`matcher.rs:21`](../../userland/acpi_replay_proofs/tests/matcher.rs#L21 "the_committed_machines")). It also runs
every class, subclass and interface byte for each vendor those machines
carry, and asserts more than 100 million inputs ran with no panic ([`matcher.rs:56`](../../userland/acpi_replay_proofs/tests/matcher.rs#L56 "cases")).

## Not covered yet

- **`-acpitable` under QEMU.** Booting the image with a corpus SSDT added
  through the QEMU `-acpitable` has not been run yet.
- **Real hardware answers.** the host of the replay refuses every region access.
  How firmware behaves with real answers is tier 3 to show.

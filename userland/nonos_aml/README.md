# nonos_aml

The ACPI Machine Language interpreter of NONOS, written from the ACPI 6.5
specification (UEFI Forum) and nothing else. It runs inside `capsule_acpi`,
never in the kernel: on other systems AML runs in ring 0, where one firmware
bug or one hostile SSDT reaches all of memory. Here a table that loops, faults
or asks for a region it was not granted stops the capsule, not the machine.
`no_std` with `alloc`, no dependencies.

## What is here

| Module | What it holds | Specification |
|---|---|---|
| `block` | the definition block header, length and checksum | 5.2.6 |
| `grammar` | PkgLength, NameSeg and NameString, a bounded cursor | 20.2.2, 20.2.4 |
| `op` | every opcode value, as `Op` | 20.3 |
| `shape` | what follows each opcode, one row per operand list | 20.2.5 |
| `arena` | the node arena and its limits | |
| `parse` | the term list read into the arena, nothing executed | 20.2 |
| `namespace` | the object tree, predefined root objects, search rules | 5.3, 5.7 |
| `load` | tables loaded in order into the namespace; field unit layout | 5.2.11, 19.6.48 |
| `object` | values, references, the implicit and explicit conversions | 19.3.5, 19.6 |
| `exec` | the interpreter: methods, control flow, operators, mutexes, events, the budget | 19 |
| `region` | field access arithmetic: widths, units, UpdateRule, the Global Lock steps | 5.2.10.1, 19.6.48 |
| `exec/field` | regions, field units, IndexField, BankField, buffer fields, _REG, Load | 5.5.2.4, 6.5.4, 19.6 |
| `events` | the SCI: FADT event blocks, fixed events, GPE blocks and methods, ACPI mode | 4.8, 5.2.9, 5.6.4 |
| `ec` | the embedded controller: handshake, ECDT, _CRS ports, _Qxx | 5.2.16, 12 |
| `platform` | _INI walk, \_PIC, _OSC, inventory, _PRT, PCI paths | 5.8.1, 6.1-6.5 |
| `power` | _BIF, _BIX, _BST, _PSR decoded; the charge | 10.2, 10.3 |

## Parts

- [Reading a table, loading the namespace, running code, regions and fields](docs/interpreter.md)
- [_OSI, _OS and _REV, events, and the embedded controller](docs/platform.md)

## Limits

`Limits::DEFAULT`: a 4 MiB table, 64 levels of nesting (the parser recurses
once per level, so this bounds its stack), 1 Mi nodes per arena. Anything past
a limit, a malformed PkgLength, a package reaching past its parent, a bad
NameSeg or a string byte outside 0x01-0x7F refuses the whole table with the
offset it was found at; nothing is guessed. A failed method body leaves the
arena as it was.

## Proofs

`userland/nonos_aml_proofs` mounts these sources by `#[path]` and builds its
fixtures with its own AML encoder.

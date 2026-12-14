# nonos_smbios

`nonos_smbios` reads SMBIOS, written from DMTF DSP0134 3.x alone: the 32- and 64-bit entry points and a walk of the structure table that checks every length before it reads, so a table firmware wrote wrong ends the walk instead of reading past it ([`lib.rs:17`](src/lib.rs#L17 "SMBIOS")). It is pure, handed bytes, with no I/O. Its one user is `capsule_acpi` (its `Cargo.toml`); [nonos_smbios_proofs](../nonos_smbios_proofs/README.md) holds it and the kernel entry-point copy to the same rules.

## How it works

- [`parse_entry`](src/entry.rs#L62 "parse_entry") takes `_SM3_` (24 bytes or more, 64-bit address) or `_SM_` with its `_DMI_` part (32-bit address, length, count); each must sum to zero over its length ([`entry.rs:17`](src/entry.rs#L17 "DSP0134")).
- [`structures`](src/walk.rs#L49 "structures") stops at a length under four bytes, a formatted area past the table, strings that never end, type [`END_OF_TABLE`](src/walk.rs#L27 "END_OF_TABLE") 127, the entry point count, or [`MAX_STRUCTURES`](src/walk.rs#L28 "MAX_STRUCTURES") 4096; what came before stands.
- [`identity`](src/identity.rs#L43 "identity") serves BIOS vendor, version and date, system and baseboard maker and product, and chassis type. Serial numbers, the UUID and asset tags are never read ([`identity.rs:22`](src/identity.rs#L22 "Serial")).
- Strings shown are printable ASCII, trimmed, at most [`MAX_TEXT`](src/text.rs#L23 "MAX_TEXT") 64 bytes; anything else becomes `?`.
- Machine quirks match every listed field exactly or by prefix; a blank firmware field or an empty pattern matches nothing ([`matcher.rs:17`](src/quirk/matcher.rs#L17 "Matching")). The table [`QUIRKS`](src/quirk/table.rs#L25 "QUIRKS") ships empty.

## What it holds

| File | Holds |
|---|---|
| [`src/entry.rs`](src/entry.rs#L24 "Entry") | entry points and their checksums |
| [`src/walk.rs`](src/walk.rs#L49 "structures"), [`src/structure.rs`](src/structure.rs#L26 "Structure") | the bounded walk and one structure |
| [`src/identity.rs`](src/identity.rs#L31 "Identity") | what NONOS serves of SMBIOS |
| [`src/chassis.rs`](src/chassis.rs#L20 "chassis_name") | chassis type names (DSP0134 7.4.1) |
| [`src/text.rs`](src/text.rs#L25 "text") | strings made safe to show |
| [`src/quirk/`](src/quirk/mod.rs#L17 "quirks") | quirk types, matcher, table and the rules [`check`](src/quirk/check.rs#L32 "check") enforces |

## Run it

```
cargo test --manifest-path userland/nonos_smbios_proofs/Cargo.toml
```

The crate itself has no tests (0 run here on 2026-12-14); see [nonos_smbios_proofs](../nonos_smbios_proofs/README.md).

## Limits

- Identity fields only; no memory, processor or slot structures are interpreted.
- An entry in the quirk table comes with the driver that needs it; there is none yet.

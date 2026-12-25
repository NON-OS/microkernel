# GPUs: Intel

Part of [GPUs](gpu.md).

## The driver

`capsule_driver_intel_display` claims an Intel function of PCI class 03, sub 00 or 80
(the `INTEL_GFX` broker row, [`src/hardware/broker/scope_rows.rs:70-73`](../../src/hardware/broker/scope_rows.rs#L70-L73 "INTEL_GFX")). It takes the device
only when its id is in one of the capsule id files ([`ids.rs:27-31`](../../userland/capsule_driver_intel_display/src/ids.rs#L27-L31 "parse"), [`discover.rs:52`](../../userland/capsule_driver_intel_display/src/discover.rs#L52 "family")). With no listed id it exits
absent ([`gone.rs:35`](../../userland/capsule_driver_intel_display/src/gone.rs#L35 "EXIT_ABSENT")), and the desktop stays on the firmware framebuffer. The generation of each family, and
whether that generation sets modes, comes from `Family::gen` ([`userland/capsule_driver_intel_display/src/family.rs:60`](../../userland/capsule_driver_intel_display/src/family.rs#L60 "gen")) and `Family::sets_modes`
([`userland/capsule_driver_intel_display/src/family.rs:72-74`](../../userland/capsule_driver_intel_display/src/family.rs#L72-L74 "sets_modes")). Only Gen9 answers `MODE_SET`.
The capsule ships only in `microkernel-driver-intel-display` ([`Cargo.toml:837-841`](../../Cargo.toml#L837-L841 "microkernel-driver-intel-display")) and has never been booted
on a machine. Its proofs run against a register model ([`userland/intel_display_proofs/src/model`](../../userland/intel_display_proofs/src/model)).

## Families

The id files name each id with a family tag ([`userland/capsule_driver_intel_display/src/family.rs:41`](../../userland/capsule_driver_intel_display/src/family.rs#L41 "from_tag")); the family decides the generation.

| Family | Display | Ids in | With the Intel profile | Display PRM (Intel doc no.) |
|---|---|---|---|---|
| Ivy Bridge and older | Gen7 and older | none | GOP | 2012 and older volumes |
| Haswell | Gen7.5 | `gen7_5_ids.txt` | takeover | Vol 11a Display, 690989 |
| Broadwell | Gen8 | `gen8_ids.txt` | takeover | Vol 11 Display, 690828 |
| Skylake | Gen9 | `gen9_ids.txt` | mode set | Vol 12 Display, 685893 |
| Kaby, Coffee, Comet Lake | Gen9 | `gen9_ids.txt` | mode set | Kaby Lake Vol 12, 723969 |
| Apollo, Gemini Lake | Gen9 LP | none | GOP | Apollo Lake Vol 7, 685504 |
| Ice Lake | Gen11 | `gen11_ids.txt` | takeover | Vol 12 Display Engine, 684506 |
| Jasper, Elkhart Lake | Gen11 | none | GOP | none found apart from Ice Lake |
| Tiger Lake | Gen12 (Xe-LP) | `gen12_ids.txt` | takeover | Vol 12 Display Engine, 705833 |
| Rocket Lake | Gen12 | `gen12_ids.txt` | takeover | Vol 4 Display Engine, 705833 |
| Alder Lake S, Raptor Lake S | Gen12 | `gen12_ids.txt` | takeover | none published |
| Alder Lake P, Raptor Lake P | display 13 | `gen12_ids.txt` | takeover | none published |
| Alder Lake N | display 13 | none | GOP | none published |
| Meteor, Arrow Lake | Xe-LPD+ | none | GOP | none published |
| Lunar Lake | Xe2-LPD | none | GOP | none published |
| Iris Xe MAX (DG1) | Gen12 | none | GOP | Vol 12 Display Engine, 682696 |
| Arc A series (DG2) | Xe-HPG | none | GOP | Vol 12 Display Engines, 774520 |
| Arc B series (Battlemage) | Xe2 | none | GOP | none published |

The PRMs are on Intel "Graphics for Linux, Programmer Reference Manuals" pages
(intel.com, docs/graphics-for-linux/developer-reference/1-0/hardware-specs). They
download from `cdrdv2.intel.com/v1/dl/getcontent/<doc no.>`. The Comet and Coffee Lake
pages carry only a Configurations volume, so their display rows lean on those of Kaby Lake.
"None published" means the site had no volume for that platform on 24 October 2026.
The display volume of Rocket Lake is the same document as that of Tiger Lake.

## What the gaps mean

- **Alder Lake and Raptor Lake** are sold in most Intel laptops and desktops from 2022
  on. Their takeover is written against the registers of Tiger Lake and is unverified on
  them. Mode setting on them can only follow the PRM of Tiger Lake where register dumps from
  a real machine show the same layout. Without a published volume, no register that
  differs can be written.
- **Meteor Lake, Arrow Lake and Lunar Lake** have no public display volume. They stay
  on the firmware framebuffer until Intel publishes one.
- **Arc A series** has a public PRM, but no id file or engine yet. It is a discrete
  card with its own memory, so it needs a unit of its own.

## Still to check

- Each id file is unverified line by line against the Intel lists.
- On a machine, `lspci -nn -d 8086::0300` on another operating system gives the id to
  find in the files above.

# Checking the security claims yourself: The whole-image report and the authority map

Part of [Checking the security claims yourself](checking-the-claims.md).

## The whole-image report and the authority map

`tools/nonos_console.py` prints counts and checks over the tree and the built
image, one section at a time, in the order `SECTIONS` gives
([`tools/nonos_console.py:1541-1556`](../../tools/nonos_console.py#L1541-L1556 "SECTIONS")). Its counts are lines that contain a string
under `src/`, found in pure Python by its `rg` helper, which skips `target`
directories ([`tools/nonos_console.py:1222-1238`](../../tools/nonos_console.py#L1222-L1238 "target")).

```sh
python3 tools/nonos_console.py --fast safety
```

It reported 0 lines with `unwrap()`, `expect()` or `panic!()` under `src/`,
1,498 lines with `unsafe {` and 653 with `SAFETY:`, and exited 0.

Read its numbers as text counts. Its `syscalls` figure, 236 here, counts every
line holding `tag4(b"` under `src/syscall`, not the published list
(`section_syscalls`, [`tools/nonos_console.py:1306-1312`](../../tools/nonos_console.py#L1306-L1312 "section_syscalls")). Its `tcb` figure sums
the lines of a fixed list of kernel directories, every architecture included
(`trusted`, [`tools/nonos_console.py:518-521`](../../tools/nonos_console.py#L518-L521 "trusted")), which is a different measure from
`nonos-tcb`. Its capability names stop at bit 31 (`CAPABILITIES`,
[`tools/nonos_console.py:57-68`](../../tools/nonos_console.py#L57-L68 "CAPABILITIES")), so bits 32 to 35 print as a raw `bit:0x` value.

Its `attack` section copies the manifest of an attested capsule to a scratch
directory and runs `capsule-sign verify-manifest` on it. The untouched copy must
be accepted; a flipped byte, another capsule certificate and a manifest
granting `ProcessControl` must be refused; it also checks the magic of a trailer and
looks for a foreign-architecture ELF (`section_attack`,
[`tools/nonos_console.py:1459-1536`](../../tools/nonos_console.py#L1459-L1536 "section_attack")). A case that is not refused prints `NOT
BLOCKED`, and the console exits 1 (`FAILURES`,
[`tools/nonos_console.py:86-92`](../../tools/nonos_console.py#L86-L92 "FAILURES")). Two things make that section unreliable at
this commit:

- Without `nonos-sign/target/release/capsule-sign`, `verify_manifest` returns
  `None` ([`tools/nonos_console.py:1434-1436`](../../tools/nonos_console.py#L1434-L1436 "verify_manifest")). The control line still reads
  `ACCEPTED`, and every case that calls the signing tool reads `NOT BLOCKED`.
  Build the signing tool first.
- The trailer line compares the first eight bytes of a trailer with
  `TRAILER_MAGIC`, `NZKPATH2` ([`tools/nonos_console.py:54-56`](../../tools/nonos_console.py#L54-L56 "TRAILER_MAGIC")). Every
  kernel takes only a v5 capsule [attestation
  trailer](../overview/glossary-amnesic-boot.md#attestation-trailer), which
  starts with `MAGIC_V5` (`verify_v5`, [`nonos-attest-path/src/v5/path.rs:80-98`](../../nonos-attest-path/src/v5/path.rs#L80-L98 "verify_v5"));
  a v4 trailer is taken only by a [development
  image](../overview/glossary-claim-epoch.md#development-image) kernel
  (`dev_v4`, [`src/security/capsule_attest/path.rs:94-109`](../../src/security/capsule_attest/path.rs#L94-L109 "dev_v4")). Against a sealed
  trailer that line reads `NOT BLOCKED`.

`tools/nonos_system_map.py` prints the authority each built capsule holds: an
image summary, one row per capsule with its size, port and capabilities, how
many capsules hold each capability, and the holders of the twelve capabilities
it calls scarce, which it describes as acting on something the holder does not
own (`SCARCE`, [`tools/system_map_consts.py:59-63`](../../tools/system_map_consts.py#L59-L63 "SCARCE")).

```sh
python3 tools/nonos_system_map.py --fast
python3 tools/nonos_system_map.py --rare
python3 tools/nonos_system_map.py --tsv
```

Not tested in this release.

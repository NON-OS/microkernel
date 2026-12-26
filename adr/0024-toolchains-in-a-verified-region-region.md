# ADR 0024, region: where the bundles sit and how they get there

Part of [ADR 0024](0024-toolchains-in-a-verified-region.md). Proposed.

## The partition

`NONOS-TOOLS` is one GPT partition of its own type GUID:

```text
  0 .. 4096         the list: 0..8 "NONOSTL1", 8..12 version 1,
                    12..16 bundle count (at most 64), then 48 bytes a
                    bundle from 16: name 0..32 NUL padded, start 32..40
                    (bytes from the partition start), 40..48 zero;
                    zero to the end
  bundles           each on a 4096-byte boundary, sorted by start
```

The list is not trusted. It only says where a bundle starts. Each length
comes from the record the kernel baked for the name: the body, rounded to
the boundary, and the chunk hashes. The kernel refuses the whole list when:

- a start is not on the boundary, or comes before the end of the list;
- a bundle runs past the partition, or over the bundle before it;
- a name repeats, or has no baked record.

A bundle whose record holds but whose chunks do not is refused at its
first read, and the others are served. A missing partition means no
toolchain, and the boot goes on as today.

The kernel finds the partition by its type, with the rule that one entry
of a type is the only one
([`places.rs:55`](../src/hardware/block_device/gpt/places.rs#L55 "only")).
It looks on the disk chosen for the boot partition, with a lookup of its
own. It does not use `places`, which needs a store and a plan that a stick
does not have
([`places.rs:80`](../src/hardware/block_device/gpt/places.rs#L80 "places")).
Reads of the region go to the disk itself, never to the loader copy of
the boot disk, which is RAM
([`src/hardware/block_device/read.rs:37`](../src/hardware/block_device/read.rs#L37 "copy_answers")).

## On the stick

The image build writes the bundles, the list and a GPT entry of the
`NONOS-TOOLS` type. It lays them after the ESP and the store, before the
files of the model tier
([`tools/nonos_seal/media.py:83`](../tools/nonos_seal/media.py#L83 "stick_tier")), and grows
the image by their size. On a live boot the kernel reads the region in
place. Nothing is copied into RAM, and nothing is hashed until a bundle is
first opened.

The packer lays it from the first MiB past the ESP
([`stick.rs:43`](../tools/nonos_toolchain/src/stick.rs#L43 "stick")). The
seal packs each `--toolchain` tree before it builds anything and holds the
records of the bundles, byte for byte, to the file the kernel bakes, which
it never writes ([`toolchains.py:69`](../tools/nonos_seal/toolchains.py#L69 "pack")).
An image with no toolchain has no entry of the type and boots as before.

## On an installed disk

The installer writes the region between the data volume and the ESP:

```text
  262144 .. E          NONOS-DATA    the data volume, smaller by the region
  E .. T               NONOS-TOOLS   sized to the ceiling of the build
  T .. end - 33        NONOS-ESP
```

It reads the stick through `MkToolchainRead`, which the kernel allows the
two installers ([trust](0024-toolchains-in-a-verified-region-trust.md)).
It streams 1 MiB at a time and never holds a bundle whole. Each byte it
reads has passed the chunk check against the roots of the running kernel.
The call serves the body alone, so the installer hashes each checked chunk
as it streams it, writes those hashes after the body, and checks the
read-back of the target against them.

The running kernel must be the kernel the installer writes to the ESP.
The loader hashes the kernel bytes its image parser takes out of the file,
without the footer, or the whole file when it has none
([`nonos-bootloader/src/kernel_verify/verify.rs:59`](../nonos-bootloader/src/kernel_verify/verify.rs#L59 "compute_and_display_hash"),
[`nonos-bootloader/src/boot/crypto/hash.rs:44`](../nonos-bootloader/src/boot/crypto/hash.rs#L44 "kernel_hash")).
The installer hashes the same span of the file it writes, with the same
parser, and compares it with that hash, which `MkAttestStatus` gives
([copy](0024-toolchains-in-a-verified-region-copy.md#the-kernel-identity)). It refuses to
write a region otherwise, so the region and the kernel always come from
one image.

The list goes last, so an interrupted copy has no list and serves no
toolchain. An install from a stick the kernel cannot drive carries no
region.

The partition takes the ceiling of the image build, not the sum of the
bundles of today. Later releases fit until the ceiling grows, and growing
it is a new install. An update rewrites the region from the stick it
booted, before the ESP:

1. It zeroes the first sector of the list.
2. It writes the bundles.
3. It writes the list.
4. It writes the ESP.

An update cut off at any step leaves an old or new kernel facing a region
whose roots it does not hold, or one with no list. Either way nothing is
served, the boot goes on, and running the update again repairs it. No
second slot is kept: a toolchain is not needed to boot.

The layout today ([`lib.rs:17`](../userland/nonos_disk/src/lib.rs#L17 "A whole NONOS disk"))
gains one partition, which the update path learns to write
([`lib.rs:35`](../userland/nonos_disk/src/lib.rs#L35 "update")). A disk
installed before this release has no region until it is installed again,
since making room would shrink a volume that holds data.

## Writes

Every client write path refuses writes into the `NONOS-TOOLS` extent of
the boot disk, from every caller but the two installers: `block_device`
writes, the wire write and each driver client. During an install the
target disk has no extent yet. A driver capsule owns its device and can
write any sector itself; nothing but the chunk check stops it, and a chunk
that fails is EIO. The log holds one line per bundle per boot, and a
count.

The image build refuses a stick whose plan names an import that meets the
`NONOS-TOOLS` extent, since the kernel checks the imports of a plan only
against the volume and each other
([`plan_read.rs:33`](../src/fs/blockfs_volume/plan_read.rs#L33 "parse_plan")).

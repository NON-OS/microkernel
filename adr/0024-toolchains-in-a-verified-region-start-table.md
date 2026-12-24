# ADR 0024, start table: the release table, the tool trees, the rooted gate

Part of the [start](0024-toolchains-in-a-verified-region-start.md)
amendment of ADR 0024. Accepted with conditions after its security review, each met on these pages; not built.

## The release table, `nonos-ts/1`

All integers little endian:

```text
  header, 16 bytes   0..8 magic "NONOSTS1", 8..12 version 1,
                     12..16 row count, at most 64
  row, 128 bytes     0..32 program name, NUL padded;
                     32..64 bundle name, NUL padded;
                     64..72 offset of the image in the body;
                     72..80 length of the image;
                     80..112 BLAKE3 of the manifest file;
                     112..128 zero
```

`parse_starts` of `starts.rs` in `userland/nonos_toolchain_bundle/src/`,
the one the seal writes with and the kernel build reads with, refuses a
wrong magic or version, more than 64 rows, a length that is not the header
and the rows, nonzero bytes where the layout keeps zeros; a program name
that is not 1 to 24 bytes of lowercase letters, digits and `-`, starting
with a letter; a bundle name outside the rule of the
[format](0024-toolchains-in-a-verified-region-format.md) page; names not in
strictly rising order; an offset off a 4096-byte boundary, a length of zero
or past 256 MiB, a sum that overflows. From the program name P come the
service `tool.P`, the reply `endpoint.tool.P.reply`, the child pairs
`tool.P.<k>` with their replies, the namespace `systems.nonos.tool.P`, the
tree `/tmp/tc/P`, and the store stem `tc-P`.

## Where it lives, and the ledger

The seal writes the table as `policy/toolchain_starts.bin` of the trust
set, after it signs each program of each bundle (T7), from the offset and
length of its file in the packed bundle and the BLAKE3 of the manifest it
signed. It writes no table for a program whose PT_LOAD segments span past the 65 536 pages the loader maps ([`image_pages.rs:27`](../src/elf/loader/core/image_pages.rs#L27 "IMAGE_PAGES_MAX")), which a file under 256 MiB can, since the kernel build holds no image to measure; the loader still refuses such an image before it takes a frame ([`image_pages.rs:33`](../src/elf/loader/core/image_pages.rs#L33 "image_admitted")), so the seal refuses early, not alone. The order is bundles, records, seal, table, kernel. Under
`policy/` the file is in what the ledger stamps
([`mk/20-build.mk:634`](../mk/20-build.mk#L634 "find capsules keys policy")),
in the parts `tree.ledger` checks
([`ledger.rs:30`](../nonos-harden/src/tree/ledger.rs#L30 "PARTS")), and in
the proof directories a release carries
([`release.rs:34`](../nonos-verify/src/release.rs#L34 "PROOF_DIRS")).
The commit of the owner that first adds a sealed table to the tree, never S2, names it in `ROOTS` beside the records
([`release.rs:22`](../nonos-verify/src/release.rs#L22 "ROOTS")). A set with
no such file bakes an empty table, so the trust set of the tree and its
ledger stay as they are until a seal that ships a toolchain writes one;
once written, a ledger that lacks it fails `tree.ledger`.

The kernel reads it through `baked_trust!`
([`baked_trust.rs:25`](../src/security/nonos_trust_anchor/baked_trust.rs#L25 "NONOS_BAKED_TRUST"))
in `starts.rs` of `src/fs/toolchains/`, whole in `.rodata` through
`black_box` as the records are
([`records.rs:30`](../src/fs/toolchains/records.rs#L30 "static RECORDS")).
A new `build_toolchain_starts.rs`, called beside the records, prints
`rerun-if-changed` for the file itself, parses it and fails the build on:

- a row whose bundle has no baked record, or whose range passes its body;
- a row whose length, with the scratch its bundle needs (its hashes, a
  chunk, a bounce), passes 256 MiB;
- a service with no `TOOL_TREES` row whose bundle is the bundle of the row;
- a row hash that is not the BLAKE3 of `capsules/tc-P.manifest.bin` of the
  same set;
- a manifest that declares a bit outside the ceiling
  ([bounds](0024-toolchains-in-a-verified-region-start-bounds.md#the-caps-ceiling));
- a service, reply, child pair or namespace of a row equal to one of an
  embedded tool `MkToolRun` starts
  ([`registry.rs:29`](../src/userspace/tool_capsules/registry.rs#L29 "embedded_tools")),
  or to a name or namespace baked for a spawn site
  ([`baked_names.rs:31`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/baked_names.rs#L31 "CORE")).

**On a release.** A release bakes the trust set of the tree alone: the
build refuses a set named at build time
([`build_baked_trust_rule.rs:22`](../build_baked_trust_rule.rs#L22 "TEST_TRUST")),
and no new variable stands in for the table. A development build with a
test set bakes the table that set holds. The file goes out with the policy
directory and the ledger of the release, so what a release starts this way
is public once S3 lands.

## The `TOOL_TREES` rows

`ToolTree` gains a field `bundle`, the name of a bundle or none
([`tool_trees.rs:25`](../src/security/local_build/tool_trees.rs#L25 "pub struct ToolTree")),
none for cc-test, rustc-test and go-test. Each row of the table adds one,
for example `systems.nonos.tool.cargo`, `/tmp/tc/cargo`, `tool.cargo`,
`endpoint.tool.cargo.reply`, bundle `rustc`. `is_tool_name` covers the
child pairs too, so no signed form or load takes one. The run is rooted at
`<tree>/<boot>.<n>` and marked a tool started by a caller. No tree holds
another, which a proof checks. vfs keeps the list built in
([`tool_trees.rs:26`](../userland/capsule_vfs/src/store/owned/tool_trees.rs#L26 "TOOL_TREES"))
and gains `TREE_BUNDLES`; it makes `/tmp/tc` and each tree at seed, and a
proof reads both files and holds them equal.

## The rule of the rooted gate

A rooted caller reaches its root alone
([`rooted.rs:53`](../userland/capsule_vfs/src/server/fs_gate/rooted.rs#L53 "within")),
else EACCES ([`userland/capsule_vfs/src/server/fs_gate/refuse.rs:53`](../userland/capsule_vfs/src/server/fs_gate/refuse.rs#L53 "EACCES")).
`own_toolchain.rs` beside it answers once more, only when `within` refuses:

1. The tree of the root has a bundle B in `TREE_BUNDLES`.
2. The op names one path, which normalizes, `..` taken away before the
   test, so `/toolchains/B/../C` is `/toolchains/C` and refused.
3. `OP_STAT` of `/toolchains` itself is served: a walk from the top, as a
   realpath makes, finds the directory, and nothing in it.
4. `OP_STAT`, `OP_LIST`, `OP_DIRSTAT`, or `OP_OPEN` whose flags ask no
   create, truncate, append or write, as the read-only gate reads them
   ([`userland/capsule_vfs/src/server/fs_gate/read_only.rs:63`](../userland/capsule_vfs/src/server/fs_gate/read_only.rs#L63 "open_writes")),
   are served for `/toolchains/B` and below; a flags word that cannot be
   read is a write.
5. `OP_STAT`, and `OP_OPEN` for read alone, of exactly `/capsules/tc-Q.nonos_id_cert.bin`,
   `.manifest.bin` and `.zk_trailer.bin` for each Q whose tree has B in `TREE_BUNDLES`, the
   signed files of a chain start ([clients](0024-toolchains-in-a-verified-region-start-clients.md)).

Else EACCES as before; the read-only gate still answers EROFS for a write there, and a write on a
handle opened read only stays refused by the handle. A child of a run is rooted in the root of its
starter, so it reads the same bundle. vfs takes the bundle from the root the kernel answers, never from
a payload field. A rustc of a bundle takes its sysroot from its configuration as `--sysroot=/toolchains/B`, as rustc-test passes one
([`compile.rs:28`](../userland/nonos_rustc/drive/compile.rs#L28 "--sysroot")), never from `current_exe`, which names a store path.

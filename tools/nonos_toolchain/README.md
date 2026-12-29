# nonos_toolchain

The packer of [ADR 0024](../../adr/0024-toolchains-in-a-verified-region.md):
a toolchain tree built for NONOS, packed into one `nonos-tc/1` bundle by
[`nonos_toolchain_bundle`](../../userland/nonos_toolchain_bundle/README.md),
held to a budget, with the record the kernel bakes for it.

```sh
cargo run --release -- pack NAME TREE OUT BUDGET [--part BUNDLE]...
cargo run --release -- show BUNDLE
cargo run --release -- region OUT BUNDLE...
cargo run --release -- records OUT BUNDLE...
cargo run --release -- join OUT RECORDS...
cargo run --release -- budget NAME
cargo run --release -- stick IMAGE RECORDS BUNDLE...
cargo run --release -- check IMAGE RECORDS
```

`pack` and `show` print one `key value` a line: the name, the root as hex,
the body, table and chunk counts the kernel bakes, the entry count, the
longest path and the size of the file
([`tools/nonos_toolchain/src/main.rs:118`](src/main.rs#L118 "print_record")).

`region` writes the `NONOS-TOOLS` partition: the list, then each bundle
on the 4096-byte boundary after it, sorted by name
([`region.rs:19`](src/region.rs#L19 "region")). `records` writes the
records file the kernel is built with. Both check every bundle whole, each
chunk against its hash, before they place it. `join` writes one records
file of several, for a kernel whose image lays bundles recorded apart.

`stick` lays that partition onto a stick image the seal made
([`stick.rs:43`](src/stick.rs#L43 "stick")): from the first MiB past
everything the image holds, the image grown by the region, an entry of type
`d2f862a1-c9ef-4427-b765-b5abdb9e9002` named `NONOS-TOOLS` added to both
copies of the table, the backup moved to the new end and the protective MBR
grown with it. It prints the first and last sector. It first compares the
records of the bundles with RECORDS, the file the kernel of the image bakes,
and touches nothing when they differ, since that kernel would serve none of
them.

`check` reads a stick or an installed disk image, read only, the way the
kernel that bakes RECORDS and its vfs read it
([`check.rs:40`](src/check.rs#L40 "check")): the one `NONOS-TOOLS`
partition, its list against RECORDS, the chunk hashes of each bundle
against its root, each chunk against its hash, and the table vfs mounts.
It prints `tools FIRST LAST`, then `served NAME start S chunks C entries E`
for each bundle, or the first step that refuses. An image that passes but
whose booted kernel serves nothing puts the fault in the booted read path,
not in the bytes on the disk.

## Budgets

Each name an image may ship has a budget, and the whole region a ceiling of
6 GiB ([`budget.rs:14`](src/budget.rs#L14 "CEILING"),
[`tools/nonos_toolchain/src/budget.rs:27`](src/budget.rs#L27 "BUDGETS")). `budget NAME` prints it for
the image build to pass to `pack`, and a name with none is refused. Go is
measured (283 MB); the others are the room each build is allowed until its
first measured size replaces it. The ceiling holds every budget at once, and
an installed region will be sized to it.

`java-test` and `r-test` are not toolchains: they are the packs of two
development test runners, read-only data far past what the store loads,
which the seal of a development image lays here and vfs serves at
`/toolchains/java-test/java-test.pack` and `/toolchains/r-test/r-test.pack`.
Their budgets are their measured sizes with room to grow
(`tools/nonos_test_image/store-sizes.txt`). The kernel bakes their records
from a file the Nix build of that kernel writes, named by
`NONOS_TOOLCHAIN_RECORDS`, which a release kernel refuses, so a release
bakes `records.bin` alone and lays neither. A development image given
toolchains as well bakes the records of both, joined
(`tools/nix/image.nix`, `tools/nonos_seal/test_region.py`).

## A development image with toolchains

With the trees built by `userland/nonos_rustc/build.sh` and
`userland/nonos_llvm/build.sh`, from the checkout:

```sh
tc() { cargo run -q --release --locked --manifest-path tools/nonos_toolchain/Cargo.toml -- "$@"; }
mkdir -p target/toolchains
tc pack llvm target/nonos_llvm/llvm target/toolchains/llvm.tc "$(tc budget llvm)"
tc pack rust target/nonos_rustc/rust target/toolchains/rust.tc "$(tc budget rust)"
tc records nonos-data/toolchains/records.bin target/toolchains/llvm.tc target/toolchains/rust.tc
tools/nonos-dev-image --profile qemu \
  --toolchain llvm=target/nonos_llvm/llvm --toolchain rust=target/nonos_rustc/rust
```

The records file is the one the kernel bakes, so it is written by hand and
committed with the change that ships the toolchains; the seal packs the same
trees again, and stops before any build when their records differ from it
(`tools/nonos_seal/toolchains.py`). A sealed image takes the same
`--toolchain` arguments: `nix run .#seal -- --toolchain ...`.

To install that image with its toolchains, boot it whole as a stick beside
a blank disk large enough for the tools partition, 9 GiB at least
(`MIN_DISK_SECTORS` and `TOOLS_SECTORS` in
`userland/nonos_disk/src/layout/sizes.rs`):

```sh
nix run .#qemu -- --image <the dev image> --stick --install-target 16
```

Any other boot copies the store to a data disk without the partition table,
so the toolchains would not reach the installer; the launcher refuses it
([`install_target.py:33`](../nonos_qemu/install_target.py#L33 "carries_tools")).

Without an IOMMU the kernel brings up one storage controller beside the
display, and the boot disk takes it, so the launcher puts the target
behind an Intel IOMMU unless a lane names another
([`pkg_drive.py:56`](../nonos_qemu/pkg_drive.py#L56 "iommu")).

Install from the window ([`docs/install/install-to-disk.md`](../../docs/install/install-to-disk.md))
or with `install-cli write <word>` ([`userland/tool_install/README.md`](../../userland/tool_install/README.md)),
then boot the written disk alone with `nix run .#qemu -- --installed`.

## What it refuses

- A link, a device, a socket or a name that is not UTF-8 anywhere in the
  tree: a bundle holds directories and files alone, and a second name
  ships its bytes twice ([`tree.rs:31`](src/tree.rs#L31 "read")).
- A tree the format refuses, with its rule, or a path vfs serves past 255 bytes.
- A bundle past its budget, naming its size, the budget and its ten
  largest files ([`pack.rs:57`](src/pack.rs#L57 "pack")), and a region past
  the ceiling, naming its size.
- A stick whose table is not whole in both copies, already holds a tools
  partition, or has no free entry, and records that differ from the file the
  kernel bakes, naming the first bundle that differs.
- A part file that is no bundle, every chunk checked, or a tree that does
  not merge with its parts: a file meeting a path of a part
  ([`pack.rs:88`](src/pack.rs#L88 "meet")). The part entry takes its name
  and root from the part file itself, so neither can be mistyped.

A file is a program, mode 0755, when any execute bit is set on the host,
and data, mode 0644, otherwise.

## Tests

`cargo test`: a tree packed and read back with a part, a link refused, the
budget at and past its edge, a part that meets the tree or is no bundle, and a
bad bundle name (`tests/pack.rs`); a served path at and past 255 bytes, also of
a part (`tests/served.rs`); a region read back the way the kernel reads it, and
a broken bundle or a repeated name refused (`tests/region.rs`); every budget a
valid name and all of them within the ceiling, a bundle past the budget kept
for its name, and a region past a ceiling (`tests/budget.rs`); a stick with the
region and one without each a table a firmware takes, checked by a reader apart
from the packer, the list in the image parsed by the bundle crate and pointing
at bundles whose roots are the records, records that differ refused with the
image untouched, and a second region or a broken header refused
(`tests/stick.rs`).

# ADR 0024, plan: the units in order

Part of [ADR 0024](0024-toolchains-in-a-verified-region.md). Proposed.

| Unit | What lands | Trust path | Its tests |
|---|---|---|---|
| T1 | `userland/nonos_toolchain_bundle`: the parser, the writer, the chunk hashes and the root, `no_std`, entries read by index | no | round trip; each rule of the format page broken and refused; the root changes with any byte of the body or the hashes; a chunk check and the chunks a range touches; a fuzz target |
| T2 | `tools/nonos_toolchain`: the packer, the budgets, the image ceiling, a bundle of each toolchain, the longest path and the size of each recorded | no | a tree that breaks a rule is refused; a bundle past its budget fails naming its size; every bundle reads back |
| T3 | the image: `NONOS-TOOLS` with its list and GPT entry on the stick, the committed records file | no | an image with the region and one without both boot as today; the image build refuses bundles whose records are not, byte for byte, the records of its kernel, and a region with an empty records file |
| T4 | the kernel: the partition lookup, the list rules, the vfs mark and the installer check, `MkToolchainList`, `MkToolchainRead`, the cache, the write refusal | yes | a swapped region; a hostile list; a changed table and a changed chunk after boot; a capsule of the vfs namespace loaded by `MkCapsuleLoad`; a capsule with the name of an installer and another image; a dead pid reused; a range over two chunks; a read past the body; a write into the extent |
| T5 | vfs: `/toolchains` served read only through the calls, parts merged, the table caps | yes, the vfs gate | reads inside and across entries; EROFS on every write form; the real rustc and LLVM trees merged; a part with a meeting file or a wrong root refuses the bundle |
| T6 | the installer and the update: the call that gives the installers the loader kernel hash, the region streamed, read back, sized to the ceiling, the list last; in parts T6a to T6d ([copy](0024-toolchains-in-a-verified-region-copy.md)) | yes, the disk | an install carries the region; a stick with a bad region installs none; an update cut off at each step serves nothing and boots; an update rewrites the region before the ESP |
| T7 | the seal: the programs of each bundle signed as capsules, each ELF equal to its file in the bundle | yes, seals | a development seal signs them with the throwaway keys; a program that differs from its bundle file is refused; enrollment slots counted per language |
| T8 | the start route of the [start](0024-toolchains-in-a-verified-region-start.md) amendment, units S1 to S10, after T5, T7 and the flip of ADR 0004 past C0 to C4 | yes, spawn | the [tests](0024-toolchains-in-a-verified-region-start-tests.md) page |

## Enrollment

The capsule root holds 256 slots and the release catalogue uses about 170
([review](0024-toolchains-in-a-verified-region-review.md), finding 7). T2
counts the programs each toolchain must start by name; if the sum does not
fit, T7 waits on a reviewed change that grows the tree or gives the
toolchains a root of their own, and the plan of keys and their expiry
comes with it.

## The order

T1 and T2 make and read files on the build host and need no review. T3
changes what the image carries and nothing it trusts. T4 to T7 land one at
a time, each after a review of its diff. T8 waits on its amendment.

## The owner

The release seal, the release keys, the roots, `VERSION` and the decision
to ship a toolchain in a release belong to the owner. Every unit is built
and tested on a development image first.

## Done

A booted release image on which a person types `cargo build` for ripgrep
in the Terminal and runs the result, and `cc`, `python`, `go` and each
other language the same, each recorded with the commit, the image sha256,
the command, KVM or TCG, and the serial log sha256. `cargo build` also
needs the programs of its own bundle it starts, such as `rustc` (T8, the
chain of the [start](0024-toolchains-in-a-verified-region-start-chain.md)
amendment); its build scripts and proc macro hosts, local builds, and the
run of the result, which need the later record of the local form on a
release, an open item of that amendment; and the crate sources, vendored
in the bundle, or fetched only once a later record grants a bundle program
the network. Each is a named dependency of Done.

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
cargo run --release -- budget NAME
```

`pack` and `show` print one `key value` a line: the name, the root as hex,
the body, table and chunk counts the kernel bakes, the entry count, the
longest path and the size of the file
([`main.rs:98`](src/main.rs#L98 "print_record")).

`region` writes the `NONOS-TOOLS` partition: the list, then each bundle
on the 4096-byte boundary after it, sorted by name
([`region.rs:19`](src/region.rs#L19 "region")). `records` writes the
records file the kernel is built with. Both check every bundle whole, each
chunk against its hash, before they place it.

## Budgets

Each name an image may ship has a budget, and the whole region a ceiling of
6 GiB ([`budget.rs:14`](src/budget.rs#L14 "CEILING"),
[`budget.rs:20`](src/budget.rs#L20 "BUDGETS")). `budget NAME` prints it for
the image build to pass to `pack`, and a name with none is refused. Go is
measured (283 MB); the others are the room each build is allowed until its
first measured size replaces it. The ceiling holds every budget at once, and
an installed region will be sized to it.

## What it refuses

- A link, a device, a socket or a name that is not UTF-8 anywhere in the
  tree: a bundle holds directories and files alone, and a second name
  ships its bytes twice ([`tree.rs:31`](src/tree.rs#L31 "read")).
- A tree the format refuses, with the rule it breaks.
- A bundle past its budget, naming its size, the budget and its ten
  largest files ([`pack.rs:51`](src/pack.rs#L51 "pack")), and a region past
  the ceiling, naming its size.
- A part file that is no bundle, every chunk checked, or a tree that does
  not merge with its parts: a file meeting a path of a part
  ([`pack.rs:82`](src/pack.rs#L82 "meet")). The part entry takes its name
  and root from the part file itself, so neither can be mistyped.

A file is a program, mode 0755, when any execute bit is set on the host,
and data, mode 0644, otherwise.

## Tests

`cargo test`: a tree packed and read back with a part, a link refused, the
budget at and past its edge, a part that meets the tree or is no bundle,
and a bad bundle name
(`tests/pack.rs`); a region read back the way the kernel reads it, and a
broken bundle or a repeated name refused (`tests/region.rs`); every budget
a valid name and all of them within the ceiling, a bundle past the budget
kept for its name, and a region past a ceiling (`tests/budget.rs`).

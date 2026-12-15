# API reference

The API reference of NONOS is built from the code with rustdoc: every
module, type, function and constant of the kernel and of 192 library crates,
each linked to its source line. One command builds it on the machine you run
it on; nothing is published.

| At a glance | Value |
|---|---|
| Kernels | 2: `nonos_kernel` for x86_64 and for aarch64 |
| Library crates | 192, listed in [`tools/api_docs/crates.txt`](../../tools/api_docs/crates.txt) |
| Built | 194 of 194 |
| HTML pages written | 65,115 |
| Time, empty target directory | 434 s on a 4-core cloud container |
| rustdoc warnings | 118: 19 in the x86_64 kernel, 22 in the aarch64 kernel, 77 over the crates |

Measured on 2026-12-15 at commit `b3b58839cc` with
`python3 tools/api_docs/api_docs.py --arch both --check` in the dev shell.

## Build it

```
nix develop -c python3 tools/api_docs/api_docs.py --arch both
```

Then open `target/api-docs/index.html`. It lists every crate with its
directory and its warning count, and links each one that built. Other forms:

```
nix develop -c python3 tools/api_docs/api_docs.py                 # the x86_64 kernel and every listed crate
nix develop -c python3 tools/api_docs/api_docs.py --arch none     # the listed crates only
nix develop -c python3 tools/api_docs/api_docs.py --only nonos-proof-verify
nix develop -c python3 tools/api_docs/api_docs.py --check         # exit 1 when one does not build
```

## How it works

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
  list[crates.txt] --> tool[api_docs.py]
  tool -->|x86_64-nonos.json, build-std| k64[kernel x86_64]
  tool -->|aarch64-nonos.json, nonos-arch-preview| ka[kernel aarch64]
  tool -->|cargo doc --no-deps, per crate| host[192 crates]
  k64 --> idx[target/api-docs/index.html]
  ka --> idx
  host --> idx
```

- The kernel is documented for its own target, with core and alloc built
  from source (`STD`, `kernel`,
  [`tools/api_docs/api_docs.py:37`](../../tools/api_docs/api_docs.py#L37 "STD")).
  The aarch64 kernel needs `nonos-arch-preview`, since the release profile
  ships x86_64 only and the build stops without it.
- Each library crate is documented from its own directory with
  `cargo doc --no-deps`. A crate that commits a `Cargo.lock` is held to it
  with `--locked`; for one that does not, the lock file cargo writes for the
  run is deleted after, so the tree is left as it was (`cargo_doc`,
  [`tools/api_docs/api_docs.py`](../../tools/api_docs/api_docs.py)).
- The pages are the doc comments already in the code: `//!` for a module and
  `///` for an item.

## What is in the list

Every library crate outside `userland/vendor`, `userland/upstream-src` and
`third_party` that is not a capsule, a proof crate, a fuzz target or a test
was tried; those that build on a Linux host are listed. Capsules build for a
NONOS target and proof crates are tests. Two are left out by name, with the
reason in the list: `nonos-bootloader`, whose build script needs the UEFI
target, and `verification/verus`, which needs the Verus toolchain.

## Limits

- `--no-deps`: a type from a dependency is named, not linked.
- `--check` fails on a crate that does not build, not on a warning.
- The 118 warnings are broken intra-doc links and HTML-like text in doc
  comments, for example `<why>` in `src/sys/bringup/not_spawned.rs`.
- The pages are built, not served: hosting them is a release decision.

## Check it yourself

```
nix develop -c bash -c 'SECONDS=0; python3 tools/api_docs/api_docs.py --arch both --check; echo $SECONDS s'
find target/api-docs -name '*.html' | wc -l
git status --short     # nothing: no lock file left behind
```

## See also

- [Build NONOS](README.md)
- [tools/api_docs](../../tools/api_docs/README.md)
- [Code map](../code-map/README.md): every directory, module and crate.

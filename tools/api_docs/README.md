# api_docs

`api_docs` builds the API reference of NONOS with rustdoc: the kernel, and
every library crate listed in [`crates.txt`](crates.txt). It writes the pages
to `target/api-docs/` and one `index.html` that links each crate. Nothing is
published; the pages stay on the machine that built them.

The pages are the doc comments already in the code (`//!` for a module,
`///` for an item), with every type, function and constant linked to its
source line.

```
nix develop -c python3 tools/api_docs/api_docs.py                 # x86_64 kernel and every listed crate
nix develop -c python3 tools/api_docs/api_docs.py --arch both     # both kernels and every listed crate
nix develop -c python3 tools/api_docs/api_docs.py --arch none     # the listed crates only
nix develop -c python3 tools/api_docs/api_docs.py --only nonos-proof-verify
nix develop -c python3 tools/api_docs/api_docs.py --check         # exit 1 when one does not build
```

The dev shell carries the pinned nightly toolchain; the kernel needs it for
`-Zbuild-std` (`api_docs.py`, `STD`).

| Part | Built with | Output |
|---|---|---|
| kernel, x86_64 | `--target x86_64-nonos.json`, build-std core and alloc | `target/api-docs/kernel/x86_64-nonos/doc/nonos_kernel/` |
| kernel, aarch64 | as above, with `--features nonos-arch-preview` | `target/api-docs/kernel/aarch64-nonos/doc/nonos_kernel/` |
| listed crates | `cargo doc --no-deps` in each crate directory, `--locked` when it commits a `Cargo.lock` | `target/api-docs/host/doc/<crate>/` |

The aarch64 kernel needs the preview feature because the release profile
ships x86_64 only; the build stops with that message without it.

## The list

`crates.txt` holds one crate directory a line, from the repository root. A
crate is listed when `cargo doc --no-deps` builds it on a Linux host from its
own directory. A crate that commits no `Cargo.lock` gets one from cargo for the
run, and `api_docs.py` deletes it after, so the tree is left as it was. Capsules and proof crates are left out: a capsule
builds for a NONOS target, and a proof crate is tests.

## Limits

- `--no-deps`: a type from a dependency is named, not linked.
- The warning count is the one rustdoc prints (broken intra-doc links, HTML in a
  doc comment); `--check` fails on a crate that does not build, not on
  a warning.

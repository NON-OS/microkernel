# nonos_ocaml: OCaml for NONOS

OCaml 5.5.2, the newest 5.x release (`tools/nonos_ocaml/pins.py`), built as
a cross compiler: `ocamlopt.opt` and `ocamlc.opt` run on the build machine
and make native NONOS programs over the NONOS C library
(`userland/nonos_musl`), with the runtime, the standard library, unix,
str, runtime_events and the systhreads library built for NONOS, and
`ocamlrun`, the bytecode interpreter, a NONOS program of its own. The
OCaml source is compiled as released, with no patch. Nothing here runs
under the Linux personality. It builds for x86_64 and aarch64.
`native.sh` lays out the toolchain that runs on NONOS itself, the bytecode
compiler and toplevel under `ocamlrun` ([`native.md`](native.md)). This
page is for someone building OCaml for NONOS or checking what was built
and run.

## Building

```
userland/nonos_musl/build.sh target/nonos_musl
userland/nonos_ocaml/build.sh target/nonos_ocaml
userland/nonos_ocaml/suite/build.sh target/nonos_ocaml
```

For aarch64 each step takes the machine, and each output has a directory
of its own (`target/nonos_musl-aarch64`, `target/nonos_ocaml-aarch64`, with
`NONOS_MUSL` naming the first).

`build.sh` takes the source from `python3 -m nonos_ocaml` (run in `tools/`),
which fetches `ocaml-5.5.2.tar.gz` into `target/src-cache`
(`NONOS_SRC_CACHE`) from the first place of `pins.URLS` that answers:
caml.inria.fr/pub/distrib, then the orig tarball of deb.debian.org. The
`ocaml-5.5.2.tar.gz` of the GitHub releases is another archive with
another sha256, so it is not one of them. Each is refused unless its sha256 is the
pinned one. That sha256 was taken of the caml.inria.fr file, whose sha512
is the one the `SHA512SUM` list of the release gives (`pins.SHA512`); the
Debian orig tarball is the same bytes. `source.py` unpacks it under
`target/ocaml`, refusing links and paths that leave the tree.

OCaml builds a cross compiler only with a compiler of the same release
for the build machine first in `PATH` (`INSTALL.adoc` of the release).
`host.sh` builds that one once into `target/nonos_ocaml-host/prefix`.
`build.sh` then runs `configure --target=ARCH-unknown-linux-musl` with
`nonos-cc` as the C compiler, clang for the target as the assembler and the
arguments of `configure.args`, and `make crossopt` and `make installcross`
of the release (`Makefile.cross`). The output: `OUT/cross`, the compiler and
the libraries of the target; `OUT/ocamlrun`; `OUT/hello`, `hello.ml`
compiled by the cross `ocamlopt` (the standard library, a second domain, an
effect handler); `OUT/native`, what the native check printed. `JOBS`
(default 2) is the make parallelism. The build tree and the install of one
machine take about 900 MB, the host compiler 410 MB.

## What makes it native

Every object and archive of the target under `OUT/cross/lib` is held to
`tools/nonos-native-check objects`: none traps into the kernel by itself.
Three files there are of the build machine and are left out, named in
`build.sh`: `compiler-libs/main.o` and `optmain.o`, which the cross
compiler is linked from, and `profiling/profiling.o`. `ocamlrun`, `hello`
and `ocaml-test` are held to `nonos-native-check program`: a static PIE
with relative relocations alone, every function that traps the function of
that name in the NONOS C library.

## Not built, and why

| Part | Why |
|---|---|
| natdynlink, `Dynlink` of native code, shared stub libraries (`dllunix.so`) | NONOS has no shared object and no dynamic loader (`--disable-shared`); `nonos-cc` refuses `-shared`. A bytecode program that needs C stubs is linked with them, `-custom` or `-output-complete-exe` |
| `ocamldebug` | it starts the program it debugs as a process of its own |
| `ocamltest` | it starts each test as a process; `ocaml-test` runs the tests in one program (`suite/README.md`) |
| `ocamldoc`, the debug and instrumented runtimes | tools of the build machine, not carried |
| zstd compression of compiled files | zstd is not built for NONOS (`--without-zstd`); the host compiler is built without it too, as the cross compiler links the compression library of the host one |
| `ocamloptp` programs | `profiling.o` is installed for the build machine by `make installcross` |
| `-pack` with native code | configure finds no partial linker for the target (`native_pack_linker: false`) |

## Domains, threads and signals

`calls.md` says how the runtime meets the calls of NONOS: each domain and
each systhread is a pthread of the C library, and what is refused.

## Checks

- `test/run.sh [OUT [arch]]`: the configuration of the cross compiler, the
  native check of the three programs, no `dlopen` or `dlsym`, `trap.c`
  refused. On x86_64 the same objects are linked with the stock musl and
  run here: `hello` and its bytecode build print `test/hello.expected`, and
  `test/host.sh` runs `ocaml-test`, plain and under the call probe.
- `suite/check.sh`: the runner of `ocaml-test` held to its fixture.
- `cd tools && python3 -m unittest discover -s nonos_ocaml -t .`: the pin,
  the unpack, the test blocks, the choice of the cases, the wrap and the
  pack.

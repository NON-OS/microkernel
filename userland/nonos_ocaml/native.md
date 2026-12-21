# OCaml on NONOS itself

`native.sh` lays out the OCaml toolchain that runs on NONOS: `ocamlrun`, the
bytecode interpreter `build.sh` builds as a NONOS program, with `ocamlc`,
the bytecode compiler, and `ocaml`, the toplevel, both bytecode that runs
under it. OCaml is then written, compiled and run on a booted image with no
build machine. This page is for someone building that layout, measuring it
or using it.

## How it is made

- `ocamlc` and `ocaml` are linked by the cross `ocamlc.opt` from the
  compiler libraries of the target (`ocamlcommon.cma`, `ocamlbytecomp.cma`,
  with `ocamltoplevel.cma` for the toplevel), so their configuration is the
  one of the NONOS build and the bytecode they make is for the `ocamlrun` of
  the layout.
- A bytecode build starts no other program: `ocamlc` writes the program
  itself, and the toplevel compiles each phrase into the running
  interpreter. Neither needs a C compiler, an assembler or a linker on
  NONOS.
- The standard library is carried alone: its interfaces, `stdlib.cma`,
  `std_exit.cmo`, and `runtime-launch-info` and `ld.conf`, which `ocamlc`
  reads to write a program. Sources, typed trees and native objects are
  left out.

## The layout

```
OUT/toolchain/bin/ocamlrun   the interpreter, a NONOS program, stripped
OUT/toolchain/bin/ocamlc     the bytecode compiler
OUT/toolchain/bin/ocaml      the toplevel
OUT/toolchain/lib/ocaml      the standard library
OUT/toolchain/sizes.txt      the bytes of each
```

## Size

From builds of the pinned release on the build machine, in bytes:

| Part | x86_64 | aarch64 |
|---|---|---|
| `bin/ocamlrun`, stripped | 629 704 | 713 448 |
| `bin/ocamlc` | 3 659 556 | 3 659 606 |
| `bin/ocaml` | 3 827 673 | 3 827 723 |
| `lib/ocaml` | 5 257 398 | 5 353 582 |
| total | 13 374 331 | 13 554 359 |

79 files on either machine and no symbolic link; the longest path below
the layout is `lib/ocaml/camlinternalFormatBasics.cmi`, 38 bytes.

`ocamlc`, `ocaml` and `lib/ocaml` are bytecode, but not the same bytes
for both machines: each is compiled with the configuration of its own.

## Using it on NONOS

```
export OCAMLLIB=OUT/toolchain/lib/ocaml
ocamlrun OUT/toolchain/bin/ocamlc -o app app.ml
ocamlrun app
ocamlrun OUT/toolchain/bin/ocaml
```

A program is started by naming it to `ocamlrun`: the interpreter its first
line names is the path of the build machine.

## What it does not do

- Native code: `ocamlopt` writes assembly and runs the assembler and the
  C linker as shell command lines (`Sys.command`), and NONOS carries no
  shell, assembler or C linker program for it. Native programs are built
  with the cross compiler of `build.sh`.
- `unix`, `str`, `threads` and every library with C stubs: bytecode loads
  stubs from a shared object, which NONOS does not have, or links them in
  with `-custom`, which needs the C linker. A program that names one is
  refused when it is compiled (`Unbound module Unix`).
- `-custom` and `-output-complete-exe`, for the same reason.

## Checks

`test/native.sh [OUT]`, on an x86_64 build machine: links the runtime
objects of the NONOS build with the stock musl and, with the standard
library of the layout alone, has `bin/ocamlc` compile `hello.ml` into
bytecode that prints `test/hello.expected` (a second domain and an effect
handler among it), feeds the toplevel two phrases and holds its answer
line for line, and has a program that names `Unix` refused. The NONOS
`ocamlrun` itself is checked by `test/run.sh`. No booted run of the layout
has been made yet.

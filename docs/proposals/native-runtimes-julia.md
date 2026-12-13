# Julia: blocked on code written at run time

Part of the [native runtimes plan](native-runtimes-plan.md). This page
says why no Julia route is native today, what the interpreter and the
ahead of time compiler give, and which decision comes first. It is for
someone asked to cost Julia and a reviewer of the JIT question.

## The source

Julia 1.12.2 is the release whose checksums
`julialang-s3.julialang.org/bin/checksums/julia-1.12.2.sha256` lists; that
file names the binaries alone. The full source,
`julia-1.12.2-full.tar.gz`, is an asset of the GitHub release. nixpkgs
builds Julia 1.13.4 from `julia-1.13.4-full.tar.gz` and pins it by hash
(`sha256-VbtEQsiHo+mfKHtTxGf91eeON2NE6iqEhldC0Ton1xw=`), so a unit would
take its pin from the nixpkgs revision of `flake.lock`. Debian dropped
Julia after 11.

## Why it is blocked

| Part of Julia | What it needs | On NONOS |
|---|---|---|
| the compiler | every method instance not in the system image is compiled by LLVM ORC at run time into memory written and then executed | refused: no memory is both writable and executable, and no live page changes protection |
| the loader | `libjulia` opens `libjulia-internal` and `libjulia-codegen` with `dlopen`, and the system image is a shared object | the C library is static and has no dynamic loader |
| GC safepoints | a page turned `PROT_NONE` by `mprotect` so that every thread faults into the runtime; the fault is caught by a `SIGSEGV` handler | MkMprotect turns a live page `PROT_NONE`, but a fault is not delivered to a handler |
| GC and the profiler | signals to other threads | not delivered |
| `run` of a command | `fork`, `exec` | ENOSYS |
| the program size | the system image alone is far over 16 MiB | the kernel loads no larger program |

## What the other modes give

- **The interpreter** (`--compile=no`): the interpreter of Julia runs the
  lowered code of methods not compiled, but the system image is still
  native code loaded as a shared object, `ccall` and the GC are the same,
  and the safepoint and signal gaps remain. It removes the JIT gap only.
- **`juliac --trim`** (1.12, experimental): compiles a program and the
  part of Base it reaches ahead of time, with no code generator in the
  result. The output is still a program that loads `libjulia` and
  `libjulia-internal` as shared objects; a static link is not a mode of
  the release. It removes the JIT gap and leaves the loader, safepoint and
  signal gaps.

Neither mode is a route without three further ports: a static link of the
runtime and the image, safepoints by polling a flag in place of a page
fault, and stopping threads without a signal.

## Trust path

Julia needs the JIT decision of [the gaps page](native-runtimes-gaps.md)
first: a kernel operation that maps frames twice or turns a written page
executable. It is an ADR, the next number of `adr/` being 0008, to be
written and reviewed before any Julia unit. Even with it, the safepoint
and signal gaps stay.

## Cost

Fifteen units or more after that ADR: the static runtime, LLVM for
NONOS as a library of the program (`userland/nonos_llvm` builds clang,
not ORC in a runtime), safepoints, GC thread stops, the system image in a
pack, the test suite (`test/runtests.jl` and its files, whose count and
Linux reference are read from the pinned tree), aarch64.

## Before 2026-12-14

No.

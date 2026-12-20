# nonos_qjs: the freestanding build

How QuickJS builds with no C library: the build, the stub layer, and the
fixes it needed.

## The freestanding build

build.rs cross-compiles the C core with clang for a bare x86_64 target:

```
clang --target=x86_64-unknown-none -ffreestanding -fno-stack-protector \
      -fno-builtin -mno-red-zone -fPIC -Dalloca=__builtin_alloca -nostdinc \
      -isystem shim -isystem <clang-resource>/include -I vendor -O2
```

QuickJS assumes a hosted C library, so shim/ provides minimal headers declaring
exactly the symbols it uses (stdlib, string, stdio, math, pthread, time, and a
few more). Nothing in shim/ implements anything; it only declares. `-fPIC` is
required because the browser capsule links as a position-independent
executable.

## The stub layer

The freestanding core resolves to about seventy external symbols, and almost all
of them cost nothing:

- libm (sin, cos, pow, exp, log, fmod, and the rest): forwarded to the pure-Rust
  `libm` crate in src/math_stubs.rs.
- allocator (malloc, calloc, realloc, free, usable_size): src/alloc_stubs.rs
  over the Rust global allocator, with a header word per block carrying its size.
- mem routines (memcpy, memset, memmove, memcmp): from compiler_builtins.
- string routines (strlen, strchr, strcmp, strstr): src/str_stubs.rs.
- abort and a decimal strtod: src/misc_stubs.rs.
- pthread (single-threaded no-ops, since a capsule runs one context), zeroed
  time sources, and a minimal integer/string vsnprintf: vendor/stubs.c.

The only hand-written work of any weight is vsnprintf; everything heavy is
already in the dependency tree.

## The freestanding fixes

Two defects only show up in the freestanding, on-device build and were fixed
against the contract of the engine:

- `JS_Eval` requires its input to be NUL terminated (`input[len] == '\0'`). The
  Rust caller passes a `&str`, which is not, so the eval shim now copies the
  source into a terminated buffer before handing it to the engine. Without it
  the lexer reads past the source and faults on a page boundary.
- The runtime captures its stack top when it is created, and the browser creates
  the engine far above the frame a page script later runs from. The shim
  re-anchors the stack top before each eval and each event dispatch, so a
  shallow script cannot trip a false stack-overflow.

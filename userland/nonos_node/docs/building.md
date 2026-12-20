# nonos_node: building node

How node itself is built, and why it runs with no JIT and no fault handler.

## Building node

```
userland/nonos_musl/build.sh target/nonos_musl
userland/nonos_libcxx/build.sh target/nonos_libcxx
userland/nonos_node/build-libuv.sh target/nonos_node
userland/nonos_node/build-node.sh target/nonos_node-build
```

For aarch64 each step takes the `-aarch64` directory and the machine, as
for libuv (`build-node.sh target/nonos_node-build-aarch64 aarch64`). The
build needs clang 19.1 or later on PATH (`BUILDING.md` of the release);
`build-node.sh` refuses an older one. It runs two jobs, niced, and stops
before a stage that would start under 12 GB free.

`build-node.sh` unpacks the pinned tree, applies `patches/` with no fuzz,
writes the compiler drivers of the target (`nonos-cc` and `nonos-c++` with
[`include/linux`](../include/linux)), runs `configure.py` with `configure.args`, runs
`make node`, and refuses the result unless `check-native.sh` holds. The
gyp files link `-ldl`, `-lm`, `-lrt`, `-lpthread` and `-latomic`; the NONOS
C library holds those functions in `libc.a` and compiler-rt in the
builtins the drivers link, so each of the five is an empty archive.

**A cross build.** `--cross-compiling` builds the programs the build runs
(torque, mksnapshot, node_js2c) for the build machine with its clang, and
everything else for NONOS. Patch 0003 keeps the libraries configure names
for the target (`-static-pie`, `-L`, `-luv`) off those programs and gives
node_js2c the bundled libuv built for the build machine. A cross build has
no start-up snapshot of node (`--without-node-snapshot`): node_mksnapshot
would have to run on NONOS. node then builds its start-up state from its
JavaScript at every start; the snapshot of V8 itself is made by mksnapshot.

**What configure.args leaves out, and why.**

| Argument | Why |
|---|---|
| `--without-intl` | No ICU. small-icu would build ICU and its data with this build and run its data tools on the build machine, for `Intl`, which no part of node needs to start or to serve files and sockets; Temporal needs ICU and Rust (`--v8-disable-temporal-support`). `Intl` is undefined, and tests that need it are out of the subset. |
| `--without-inspector` | No debugger protocol, and no port it listens on. |
| `--without-npm` | npm is not node, and the subset spawns no npm. |
| `--without-lief` | LIEF writes single executable applications into a program; not used. |
| `--without-ffi` | A closure of libffi is memory both written and executed, which MkMmap refuses. |

**The libuv.** `--shared-libuv` names the directory of `build-libuv.sh`:
its headers, and `-luv`, which `-static-pie` resolves to `libuv.a`. node
therefore links the libuv built and tested in [libuv](libuv.md#building-libuv), not a second build of
`deps/uv` with other flags. `build-node.sh` refuses the poll build: node, V8
and the layout of `uv_loop_t` read `__linux__`.

## No JIT and no fault handler

MkMmap refuses memory that is both writable and executable
([`src/syscall/microkernel/memory/consts.rs:44`](../../../src/syscall/microkernel/memory/consts.rs#L44 "flags_refused")).
The C library passes the protection of an anonymous mapping to MkMmap as
asked and maps a file only private and not executable
([`userland/nonos_musl/overlay/src/nonos/map.c:73`](../../nonos_musl/overlay/src/nonos/map.c#L73 "__nonos_mmap")),
and its `mprotect` goes to MkMprotect, which refuses execute gained by a
page that is not executable and write on one that is
([`userland/nonos_musl/overlay/src/nonos/protect.c:33`](../../nonos_musl/overlay/src/nonos/protect.c#L33 "__nonos_mprotect")).
No fault reaches a handler. node is therefore built so that V8 generates
no code at run time and nothing waits for a SIGSEGV:

| Setting | Where | Effect |
|---|---|---|
| `--v8-lite-mode` | configure | `V8_LITE_MODE`; lite mode implies jitless (`flag-definitions.h`) |
| `--v8-jitless`, `v8_jitless=1` | patch 0001 | `V8_JITLESS`: the `jitless` flag is read-only and on, and `--no-jitless` is ignored (`flags.cc`, readonly flags never change) |
| `v8_enable_sparkplug=0`, `v8_enable_maglev=0` | patch 0001 | no baseline or mid-tier compiler is built |
| `v8_enable_turbofan=0` | patch 0001 | the compiler set of the target, the one node links, holds `turbofan-disabled.cc` alone; Turbofan is built into the mksnapshot of the build machine alone, which generates the builtins |
| `v8_enable_webassembly=0` | patch 0001 | no WebAssembly, and no trap handler of V8 (`src/trap-handler` is built with WebAssembly only) or guard regions of WebAssembly memory |
| `NODE_USE_V8_WASM_TRAP_HANDLER=0` | patch 0002 | node installs no SIGSEGV handler at start (`TrapWebAssemblyOrContinue`); its `--disable-wasm-trap-handler` has nothing left to turn off |
| `v8_enable_sandbox=0`, `v8_enable_pointer_compression=0` | configure defaults | no pointer cage and no guard regions around one |
| `--no-freeze-flags-after-init` | set by node at start | V8 never makes its flags read-only with `mprotect`; MkMprotect would serve that change, read-write to read-only ([`userland/nonos_musl/overlay/src/nonos/protect.c:47`](../../nonos_musl/overlay/src/nonos/protect.c#L47 "__nonos_trap")), and the flag stays as it was set |

`jitless` also makes V8 interpret every regular expression
(`regexp_interpret_all`) and reserve no code range
(`Isolate::RequiresCodeRange`), so the embedded builtins are never copied
into executable memory. `check-native.sh` reads `config.gypi` of the tree
for the five V8 settings and refuses a node whose symbols name the Turbofan
pipeline (`PipelineImpl`), `BaselineCompiler`, `MaglevCompiler`,
`trap_handler` or `TrapWebAssemblyOrContinue`.

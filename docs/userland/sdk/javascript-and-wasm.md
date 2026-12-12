# JavaScript and WebAssembly

This page is for a developer who runs JavaScript or a WebAssembly module on NONOS. Three runtimes are in the tree, each a program of the NONOS C library: `js`, QuickJS-ng 0.15.1 with its `std` and `os` modules (`userland/nonos_js`); `wasm`, the wasm3 0.5.0 interpreter with a WASI preview 1 layer of its own (`userland/nonos_wasm`); and a port of Node.js 26.15.0 (`userland/nonos_node`), of which only libuv is built. Status: `js` and `wasm` built; for Node.js, libuv built and no `node` built yet. No booted run is recorded ([rows O-R6 and O-R7](../../release/0.9.4/os-apps.md#runtimes-and-compilers)).

## js

```
userland/nonos_musl/build.sh target/nonos_musl
userland/nonos_js/build.sh target/nonos_js
```

`build.sh` fetches the pinned release files, each held to its sha256, applies `patches/` and links `bin/js`, a static PIE, after `tools/nonos-native-check` has passed it ([`userland/nonos_js/build.sh:8`](../../../userland/nonos_js/build.sh#L8 "out-dir")). For aarch64: `target/nonos_musl-aarch64 aarch64` and `target/nonos_js-aarch64 aarch64`.

Hello world, a script `hello.js`:

```js
console.log("hello from NONOS");
```

`js hello.js` runs a script or a module, and `js -e` an expression ([`userland/nonos_js/README.md:5-6`](../../../userland/nonos_js/README.md#L5-L6 "js app.js")). `os.exec` starts a program with `posix_spawn` instead of a fork (`patches/os-exec-spawn.patch`), so it needs ProcessSpawn, and a `uid` or `gid` option is refused, as NONOS has no users. `os.signal` records a handler that never runs, since no signal reaches a native process.

QuickJS is an interpreter: it writes no machine code, so the refusal of memory both writable and executable costs it nothing.

## wasm

```
userland/nonos_wasm/build.sh target/nonos_wasm
```

`build.sh` fetches the 31 files `sources.sha256` names, each held to its sum, and builds `bin/wasm` the same way ([`userland/nonos_wasm/build.sh:6`](../../../userland/nonos_wasm/build.sh#L6 "out-dir")). It runs a module as `wasm [--dir HOST[::GUEST]]... [--env NAME=VALUE]... module.wasm [args...]`.

Hello world, a Rust program built for WASI on the build machine as `test.sh` builds its two test programs ([`userland/nonos_wasm/test.sh:21`](../../../userland/nonos_wasm/test.sh#L21 "wasm32-wasip1")):

```rust
fn main() {
    println!("hello from NONOS");
}
```

```
rustc --edition 2021 -O --target wasm32-wasip1 hello.rs -o hello.wasm
```

A module reaches nothing it is not handed: its descriptors are the three standard streams and the directories `--dir` opens, its environment only what `--env` gives, and every path is resolved below the directory it names. Only `wasi_snapshot_preview1` is linked; a module that imports the 2019 `wasi_unstable` is refused at load ([`userland/nonos_wasm/wasi/wasi.c:4-5`](../../../userland/nonos_wasm/wasi/wasi.c#L4-L5 "wasi_unstable")). wasm3 interprets, so no module code is compiled to machine code.

## Node.js

```
userland/nonos_node/build-libuv.sh target/nonos_node
userland/nonos_node/build-node.sh
```

`build-libuv.sh` builds libuv, the event loop of Node.js, as a static library on the C library ([`userland/nonos_node/build-libuv.sh:5`](../../../userland/nonos_node/build-libuv.sh#L5 "out-dir")). `build-node.sh` is the recipe for `node` itself, one static PIE with V8 jitless ([`userland/nonos_node/build-node.sh:6-11`](../../../userland/nonos_node/build-node.sh#L6-L11 "jitless")); no `node` has been built from it. V8 is configured with no compiler that runs while node runs, no WebAssembly, and without ICU, the inspector and npm ([`userland/nonos_node/configure.args:14-22`](../../../userland/nonos_node/configure.args#L14-L22 "--v8-jitless")), because MkMmap refuses memory that is both writable and executable ([`src/syscall/microkernel/memory/consts.rs:44`](../../../src/syscall/microkernel/memory/consts.rs#L44 "flags_refused")).

## Not served

| What | Runtime | Why |
|---|---|---|
| a JIT | all three | no memory both writable and executable |
| native modules, `dlopen` | all three | no dynamic loader |
| `os.exec` without ProcessSpawn, `child_process` | js, node | a program starts from signed files, and only with the right |
| WebAssembly inside JavaScript | node | V8 is built without it |
| a path outside the directories `--dir` gives | wasm | the WASI layer resolves below its preopens ([`userland/nonos_wasm/README.md`](../../../userland/nonos_wasm/README.md), "What a module reaches") |

## Into an image

`js` has a capsule declaration that asks for CoreExec, IPC, Memory and FileSystem, with Debug and ProcessSpawn optional, and it is not yet included from `mk/20-build.mk`, so no image carries it ([`userland/capsule_js/Capsule.mk:7-8`](../../../userland/capsule_js/Capsule.mk#L7-L8 "not yet")). `wasm` is a development tool ([`userland/capsule_wasm/Capsule.mk:39`](../../../userland/capsule_wasm/Capsule.mk#L39 "CAPSULE_DEV_ONLY")), as are `test262`, the JavaScript conformance runner on the same engine, and `wasm-spec`, the core spec tests. The steps are on [Putting a program into an image](capsules.md).

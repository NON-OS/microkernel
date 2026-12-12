# Lua

This page is for a developer who writes Lua for NONOS. Lua 5.5.1 is built as native NONOS programs on the NONOS C library: `lua`, `luac` and `lua-test`, the interpreter with the official test suite carried inside; the Lua source is compiled as released, with no patch (`userland/nonos_lua`). Status: built. No booted run is recorded.

## Build

```
userland/nonos_musl/build.sh target/nonos_musl
userland/nonos_lua/build.sh target/nonos_lua
```

`build.sh` fetches the pinned source and test suite, each refused unless its sha256 is the pinned one, compiles every file of `src/` with `nonos-cc`, refuses an object that traps by itself, and keeps each program only as a static PIE whose every trap is in the C library ([`userland/nonos_lua/build.sh:4`](../../../userland/nonos_lua/build.sh#L4 "out-dir")). For aarch64: `NONOS_MUSL=target/nonos_musl-aarch64 userland/nonos_lua/build.sh target/nonos_lua-aarch64 aarch64`.

## Hello world

```lua
print("hello from NONOS")
```

A script needs no build step; `luac` compiles one to bytecode where a program carries it precompiled. On NONOS no capsule runs a script of your own yet: see [Into an image](#into-an-image).

## How a call reaches NONOS

Lua is ISO C over the C library, so a Lua program makes no call of its own: every request goes through a C library function and `__nonos_syscall` ([the system call layer](system-calls.md)). Lua is compiled with `LUA_USE_POSIX` ([`userland/nonos_lua/build.sh:63`](../../../userland/nonos_lua/build.sh#L63 "LUA_USE_POSIX")).

## Not served

| What | Why | Code |
|---|---|---|
| `package.loadlib`, `require` of a C module | built without `LUA_USE_DLOPEN`, so `loadlib.c` answers "dynamic libraries not enabled" | [`userland/nonos_lua/build.sh:60-63`](../../../userland/nonos_lua/build.sh#L60-L63 "LUA_USE_DLOPEN") |
| `os.execute`, `io.popen` | they reach `system` and `popen`, which start `/bin/sh` through `posix_spawn`: only a development image carries it, and only with ProcessSpawn | [`userland/nonos_musl/overlay/src/nonos/spawn.c:327`](../../../userland/nonos_musl/overlay/src/nonos/spawn.c#L327 "CAP_PROCESS_SPAWN") |
| `os.clock` | the C library keeps no processor time: the CPU-time clocks answer EINVAL, and `os.clock` reads `-1e-06` | [`userland/nonos_musl/overlay/src/nonos/sys.c:80-82`](../../../userland/nonos_musl/overlay/src/nonos/sys.c#L80-L82 "No per-process") |

## Into an image

The capsule built on this runtime is the development tool `lua-test` ([`userland/capsule_lua_test/Capsule.mk:15-16`](../../../userland/capsule_lua_test/Capsule.mk#L15-L16 "lua-test")), the interpreter with the official suite carried inside. A Lua program of its own reaches an image the same way, or as a capsule whose program is the `lua` built here and whose script is in the store; [Putting a program into an image](capsules.md) has the steps.

## Checks

`userland/nonos_lua/test/run.sh` holds the build to the native check, holds the refusal of `package.loadlib` on the Linux build, and holds that no NONOS program names `dlopen`; `userland/nonos_lua/test/lua-test.steps` drives `lua-test` on a development image.

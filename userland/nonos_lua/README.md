# nonos_lua: Lua for NONOS

Lua 5.5.1 (`tools/nonos_lua/pins.py`) built as native NONOS programs on the
NONOS C library (`userland/nonos_musl`): `lua`, `luac` and `lua-test`, the
interpreter with the official Lua test suite carried inside. The Lua source
is compiled as released, with no patch. Nothing here runs under the Linux
personality. It builds for x86_64 and aarch64. This page is for someone
building Lua for NONOS or checking what was built and run.

## Parts

- [Building, how it runs, and what the C library is asked](docs/building.md)
- [The suite runner, the tests, and what is not done yet](docs/tests.md)

## Installed size

Lua is two files, `bin/lua` and `bin/luac`, the longest path; it needs no
other. Built by `build.sh` and stripped with `llvm-strip`, in bytes:

| Program | x86_64 | aarch64 |
|---|---|---|
| `lua` | 502 568 | 601 272 |
| `luac` | 380 232 | 482 688 |

`build.sh` leaves them unstripped (`lua` is 572 800 bytes on x86_64), as
`test/run.sh` checks their symbols.

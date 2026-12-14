# go-test

A development tool: the go tool of Go 1.27.4, built for NONOS by
`userland/nonos_go/build-tools.sh`, beside the compile, asm and link
images a development kernel carries for it by name
([`named_go.rs`](../../src/security/local_build/named_go.rs)). Its runs are
rooted below `/tmp/go`, the tree of
[`tool_trees.rs`](../../src/security/local_build/tool_trees.rs), and it
asks the file service alone (`CAPSULE_IPC_PEERS := vfs_pool`).

The program is the go tool itself: `go-test ARGS` runs as `go ARGS`. The
runner of conditions C3 and C6 of the go run page, which fixes the
environment and refuses the subcommands that run other code, wraps it in
unit G4 of that page.

| | |
|---|---|
| Program | `target/upstream-go-test/bin/go-test` (`userland/nonos_go/build-tools.sh`) |
| Named images | `target/upstream-go-test/pack/{compile,asm,link}.elf`, nonos/amd64 |
| Ports | 5270 service, 5271 reply |
| Capabilities | CoreExec, IPC, Memory, FileSystem; Debug for the serial console; no network |
| Development seal | LocalSign and ProcessSpawn (`CAPSULE_DEV_OPTIONAL_CAPS`), asked at the registry entry |
| Images | development images alone (`nonos-capsule-go-test`, `nonos-dev-attest`) |
| Architectures | x86_64 alone (`nonos-ci/arch-reach/capsules.txt`) |

The kernel answers the named start EPERM to every caller until the route
of [`named_rule.rs`](../../src/security/local_build/named_rule.rs) is
granted, so a build that starts compile does not run on a booted image yet.
The design and its conditions are
[`adr/0006-clang-lld-image-bound-go.md`](../../adr/0006-clang-lld-image-bound-go.md)
and its [go run](../../adr/0006-clang-lld-image-bound-go-run.md) page; the
expected lines of a booted run are `userland/nonos_go/test/go-build.expected`.

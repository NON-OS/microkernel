# go-test

A development tool: the go tool of Go 1.27.4, built for NONOS by
`userland/nonos_go/build-tools.sh`, beside the compile, asm and link
images a development kernel carries for it by name
([`named_go.rs`](../../src/security/local_build/named_go.rs)). Its runs are
rooted below `/tmp/go`, the tree of
[`tool_trees.rs`](../../src/security/local_build/tool_trees.rs), and it
asks the file service alone (`CAPSULE_IPC_PEERS := vfs_pool`).

The program is the go tool with its runner, `cmd/go/internal/nonosrun`
of patch 0024: `go-test ARGS` runs as `go ARGS` once the runner admits
them. It fixes the environment below the root of the run, and refuses
the subcommands that run other code, `-toolexec` and `-exec`, a module
read other than `-mod=readonly` or `-mod=vendor`, and more than 2
compiles at once, each with a Linux errno as exit code.

| | |
|---|---|
| Program | `target/upstream-go-test/bin/go-test` (`userland/nonos_go/build-tools.sh`) |
| Named images | `target/upstream-go-test/pack/{compile,asm,link}.elf`, nonos/amd64 |
| Ports | 5270 service, 5271 reply |
| Capabilities | CoreExec, IPC, Memory, FileSystem; Debug for the serial console; no network |
| Development seal | LocalSign and ProcessSpawn (`CAPSULE_DEV_OPTIONAL_CAPS`), asked at the registry entry |
| Images | development images alone (`nonos-capsule-go-test`, `nonos-dev-attest`) |
| Architectures | x86_64 alone (`nonos-ci/arch-reach/capsules.txt`) |

A development kernel grants the named start of
[`named_rule.rs`](../../src/security/local_build/named_rule.rs) to a rooted
tool of the tree of go-test; any other kernel answers it EPERM. The run
`go-test build` of the go run page, which unpacks the sources it builds,
is not built yet ([go runner](../../adr/0006-clang-lld-image-bound-go-runner.md)).
The design and its conditions are
[`adr/0006-clang-lld-image-bound-go.md`](../../adr/0006-clang-lld-image-bound-go.md),
its [go run](../../adr/0006-clang-lld-image-bound-go-run.md) and
[go runner](../../adr/0006-clang-lld-image-bound-go-runner.md) pages; the
expected lines of a booted run are `userland/nonos_go/test/go-build.expected`.

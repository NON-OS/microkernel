# go-test

A development tool: the go tool of Go 1.27.5
([`mk/20-build.mk:527`](../../mk/20-build.mk#L527 "Building")), built for NONOS by
`userland/nonos_go/build-tools.sh` beside the compile, asm and link images a development kernel
carries for it by name ([Capsule.mk](Capsule.mk#L50-L55 "GO_TEST_OUT"),
[`named_go.rs:32-36`](../../src/security/local_build/named_go.rs#L32-L36 "IMAGES")). Its runs
are rooted below `/tmp/go`
([`tool_trees.rs:51-53`](../../src/security/local_build/tool_trees.rs#L51-L53 "namespace")), and
it asks the file service alone ([Capsule.mk](Capsule.mk#L42 "CAPSULE_IPC_PEERS")).

## What the runner admits

The program is the go tool with its runner, `cmd/go/internal/nonosrun` of patch 0024:
`go-test ARGS` runs as `go ARGS` once the runner admits them. It refuses, with the Linux errno
as exit code, the subcommands run, test, generate, get, install and tool, `-toolexec` and
`-exec` anywhere, a `build` or `list` without `-mod=readonly` or `-mod=vendor`, and `-p` past 2
([patch 0024](../nonos_go/patches/0024-syscall-cmd-go-tool-and-named-starts-and-the-go-test-runner.patch#L22-L41 "nonosrun")). It clears the environment and sets it again below the
build root of the run ([patch 0024](../nonos_go/patches/0024-syscall-cmd-go-tool-and-named-starts-and-the-go-test-runner.patch#L41-L48 "environment")).

## Interfaces

| | |
|---|---|
| Program | `target/upstream-go-test/bin/go-test` ([Capsule.mk](Capsule.mk#L39 "CAPSULE_PREBUILT_BIN")) |
| Named images | `target/upstream-go-test/pack/{compile,asm,link}.elf`, nonos/amd64; for nonos/arm64 in `target/upstream-go-test-aarch64` ([Capsule.mk](Capsule.mk#L55-L57 "compile")) |
| Ports | 5270 service, 5271 reply ([Capsule.mk](Capsule.mk#L22-L23 "CAPSULE_SERVICE_ENDPOINT")) |
| Capabilities | CoreExec, IPC, Memory, FileSystem; Debug for the serial console; no network ([Capsule.mk](Capsule.mk#L27-L30 "CAPSULE_REQUIRED_CAPS")) |
| Development seal | LocalSign and ProcessSpawn (`CAPSULE_DEV_OPTIONAL_CAPS`, [Capsule.mk](Capsule.mk#L35 "CAPSULE_DEV_OPTIONAL_CAPS")), asked at the registry entry ([`start_caps.rs:17`](../../src/userspace/tool_capsules/start_caps.rs#L17 "tool_start_caps")) |
| Images | development images alone (`nonos-capsule-go-test` with `nonos-dev-attest`, [`lang_tests.rs:106`](../../src/userspace/tool_capsules/lang_tests.rs#L106 "nonos")) |
| Architectures | x86_64 and aarch64, where it builds and has not been run; riscv64 waits on the Go port ([`capsules.txt:32`](../../nonos-ci/arch-reach/capsules.txt#L32 "capsule_go_test")) |

A development kernel grants the named start to a rooted tool of the tree of go-test
([`named_rule.rs:38`](../../src/security/local_build/named_rule.rs#L38 "GRANTED")); any other
kernel answers it EPERM
([`named_rule.rs:109-110`](../../src/security/local_build/named_rule.rs#L109-L110 "named")).

## Run it

On a development image built with `nonos-capsule-go-test`, the booted steps are
`userland/nonos_go/test/go-test.steps` and the expected lines
`userland/nonos_go/test/go-build.expected`
([go-test.steps](../nonos_go/test/go-test.steps#L1 "go")). Not run here.

## Limits

- The run `go-test build` of the go run page is not built: the runner admits `build` only with
  `-mod`, so on a booted image the steps of `go-test.steps` end EINVAL today
  ([runner tests](../../adr/0006-clang-lld-image-bound-go-runner-tests.md)).
- No release image carries it ([Capsule.mk](Capsule.mk#L15 "CAPSULE_DEV_ONLY")).

The design and its conditions are [ADR 0006, go](../../adr/0006-clang-lld-image-bound-go.md), its
[go run](../../adr/0006-clang-lld-image-bound-go-run.md) and
[go runner](../../adr/0006-clang-lld-image-bound-go-runner.md) pages.

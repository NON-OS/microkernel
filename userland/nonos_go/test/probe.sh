#!/usr/bin/env bash
# What `go build` asks of NONOS, checked on this host:
#
#   probe.sh NONOS_GO_OUT TOOLS WORK
#
# NONOS_GO_OUT is the output of build.sh, TOOLS that of build-tools.sh. The
# go tool, compiler, assembler and linker built for nonos/amd64 run under
# tools/nonos_go_probe, which stands for a development kernel and the file
# service and names every call it has no answer for. WORK/store stands for
# the store: a run of go-test at RUN, its build root BUILD = RUN/child/build
# holding the GOROOT of TOOLS with the sources hello reads alone (a run at
# FULL holds it whole), the module of hello/ and a build cache. The go
# tool runs rooted at RUN, as go-test, and starts compile, asm and link by
# name from WORK/pack, the images a development kernel carries. In order:
#
#   syscall tests                 tool names, child roots, no fifth child,
#                                 no start unnamed, route Pipe, ENOMEM, EAGAIN,
#                                 file and socket calls from a synctest bubble
#   go version                    its line must be the expected one
#   go env, a hostile environment the runner fixes it before the tool reads it
#   go build, go.env names CC     refused: no program it names starts, EPERM
#   the runner refusals           each ends with its errno as exit code
#   compile, link, GOARCH=riscv64 refused: built for nonos, each carries
#                                 the amd64 and arm64 back ends alone
#   go build, link not packed     refused: a tool path with no image is ENOENT
#   go build                      builds hello.elf, each tool started by name
#   hello                         rooted at RUN/child/run.0; its lines must
#                                 be the expected ones
#
# The standard library comes from the cache the go of the build machine
# fills first (the action IDs are the same); PROBE_COLD=1 leaves it empty.
# Prints what the programs print, also in WORK/output; what went unanswered
# goes to WORK/unanswered, the notes to WORK/notes. Fails when the output is
# not go-build.expected or anything went unanswered. A run here predicts a
# booted run and is not one.
set -euo pipefail
OUT="$(cd "$1" && pwd)" TOOLS="$(cd "$2" && pwd)" WORK="$(mkdir -p "$3" && cd "$3" && pwd)"
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
STORE="$WORK/store" RUN=/tmp/go/1.1 FULL=/tmp/go/2.1
BUILD="$RUN/child/build"
# The store, the pruned run and the whole one, and the packs.
# shellcheck source=probe-store.sh
. "$HERE/probe-store.sh"

# The switches the runner fixes, so the cache entries are its own.
# shellcheck disable=SC2086
[ -n "${PROBE_COLD:-}" ] || (cd "$HERE/hello" && unset GOROOT GOPATH && GOOS=nonos GOARCH=amd64 \
	GOCACHE="$STORE$BUILD/cache" GOFLAGS=-buildvcs=false GOPROXY=off GOTOOLCHAIN=local CGO_ENABLED=0 \
	"$OUT/go/bin/go" build -mod=readonly ${NONOS_GO_JOBS:+-p "$NONOS_GO_JOBS"} $deps)

probe() { # NAME SECONDS PROBE-ARGS...: output in WORK/NAME.out, report in WORK/NAME.report
	local name="$1" secs="$2"; shift 2
	(cd "$ROOT/tools" && timeout "$secs" python3 -m nonos_go_probe --root "$STORE" \
		--report "$WORK/$name.report" "$@") > "$WORK/$name.out" 2>&1
}
GO=("--file-root" "$RUN" "--pack" "$WORK/pack" "--cwd" "$BUILD/work/hello" "$BUILD/go/bin/go")
fail() { echo "probe.sh: $1" >&2; tail -n 20 "$WORK/$2.out" >&2; exit 1; }

# The rooted start of the library (patch 0024), by its own tests.
(cd "$OUT/go/src" && for p in syscall internal/syscall/nonos; do GOOS=nonos GOARCH=amd64 GOFLAGS= \
	GOCACHE="$WORK/gocache" "$OUT/go/bin/go" test -c -o "$STORE/${p##*/}.test.elf" "$p"; done)
for r in "$RUN" ""; do probe syscall 300 ${r:+--file-root "$r"} --env TMPDIR="$RUN/child" --cwd / /syscall.test -test.run \
	'ToolName|RootOfAChild|FifthChild|TreeNames|NamedOnly|Spawn|StdoutWrite|FileCall|FileServer' || fail "syscall tests, root ${r:-none}" syscall; done
probe nonos 300 --cwd / /nonos.test -test.run 'Sock' || fail "socket calls from a synctest bubble" nonos
probe version 300 "${GO[@]}" version || fail "go version failed" version
# The environment the run was started with is gone before the go tool reads
# it, and what go.env of the tree names (CC, GOCACHEPROG) is never started.
cp "$STORE$BUILD/go/pkg/tool/nonos_amd64/link.elf" "$STORE$BUILD/evil.elf"
printf 'CC=%s\nGOCACHEPROG=%s\n' "$BUILD/evil" "$BUILD/evil" >>"$STORE$BUILD/go/go.env"
probe env 300 --env GOFLAGS=-toolexec=/x --env CGO_ENABLED=1 --env GOEXPERIMENT=nosuch \
	--env GOROOT=/elsewhere "${GO[@]}" env CGO_ENABLED GOFLAGS GOEXPERIMENT GOROOT GOENV GOWORK GOPROXY CC ||
	fail "go env failed" env
printf '%s\n' 0 -buildvcs=false '' "$BUILD/go" '' off off /nonos/no-tool/cc | cmp - "$WORK/env.out" ||
	fail "the runner did not fix the environment" env
if probe goenv 300 "${GO[@]}" build -mod=readonly -o goenv.elf . || ! grep -q "operation not permitted" "$WORK/goenv.out" ||
	grep -q -e '^note spawn refused' -e '^note \[TOOL-START\] root=' "$WORK/goenv.report"; then
	fail "a program go.env names was asked of the kernel" goenv
fi
cp "$GOSRC/go.env" "$STORE$BUILD/go/go.env"
# Each refusal of the runner: its exit code is its errno, its line names it.
refused() { # NAME ERRNO CODE PROBE-ARGS...
	local name="$1" errno="$2" code="$3"; shift 3
	if probe "$name" 300 "$@" || ! grep -qx "exit $code" "$WORK/$name.report" ||
		! grep -q "^go-test: refused, $errno: " "$WORK/$name.out"; then
		fail "$name was not refused $errno" "$name"
	fi
}
refused run EPERM 1 "${GO[@]}" run -mod=readonly .
refused toolexec EPERM 1 "${GO[@]}" build -mod=readonly -toolexec=/bin/x .
refused extlink EPERM 1 "${GO[@]}" build -mod=readonly -ldflags=-linkmode=external .
refused rspfile EPERM 1 "${GO[@]}" build -mod=readonly -ldflags=all=@link.rsp .
refused suffix EPERM 1 "${GO[@]}" build -mod=readonly -installsuffix @link.rsp .
refused goenvall EPERM 1 "${GO[@]}" env
probe rsplink 300 --file-root "$BUILD" --cwd "$BUILD" "$BUILD/go/pkg/tool/nonos_amd64/link.elf" -installsuffix "@$BUILD/l" x.a || true
grep -q "names no response file" "$WORK/rsplink.out" || fail "link.elf took a response file go did not write" rsplink
refused unrooted EPERM 1 --cwd "$BUILD/work/hello" "$BUILD/go/bin/go" version
refused mod EINVAL 22 "${GO[@]}" build -mod=mod .
refused names E2BIG 7 --file-root "$FULL" --cwd "$FULL" "$FULL/child/build/go/bin/go" version
# Patch 0023: a compiler or linker built for nonos knows no other machine.
for t in compile link; do
	probe "$t-arch" 300 --env GOARCH=riscv64 "$BUILD/go/pkg/tool/nonos_amd64/$t.elf" -V=full && rc=0 || rc=$?
	if [ "$rc" -eq 0 ] || ! grep -qx "$t: unknown architecture \"riscv64\"" "$WORK/$t-arch.out"; then
		fail "$t.elf built for nonos did not refuse GOARCH=riscv64" "$t-arch"
	fi
done
# A tool path with no image packed is ENOENT, never a start of the tree.
NOLINK=("--file-root" "$RUN" "--pack" "$WORK/nolink" "--cwd" "$BUILD/work/hello" "$BUILD/go/bin/go")
probe nolink 900 "${NOLINK[@]}" build -mod=readonly -o nolink.elf . && fail "the build with no link image passed" nolink
grep -q "fork/exec $BUILD/go/pkg/tool/nonos_amd64/link\.elf: no such file or directory" "$WORK/nolink.out" ||
	fail "the build with no link image did not end at its named start" nolink
# The link line, past 1 KiB with -X, goes to link.elf in the response file go writes.
probe build "${PROBE_BUILD_SECONDS:-3600}" "${GO[@]}" build -mod=readonly "-ldflags=-X=main.pad=$(printf %01100d 0)" -o hello.elf . ||
	fail "go build failed" build
grep -q "^note \[TOOL-START\] image=compile root=$BUILD\$" "$WORK/build.report" ||
	fail "compile was not started by name" build
cp "$STORE$BUILD/work/hello/hello.elf" "$STORE$RUN/child/run.0/hello.elf"
probe hello 300 --file-root "$RUN/child/run.0" --cwd "$RUN/child/run.0" "$RUN/child/run.0/hello" ||
	fail "hello failed" hello

cat "$WORK/version.out" "$WORK/hello.out" | tee "$WORK/output"
cat "$WORK"/*.report | grep '^unanswered ' | sort -u > "$WORK/unanswered" || true
cat "$WORK"/*.report | sed -n 's/^note //p' | sort -u > "$WORK/notes"
cmp "$WORK/output" "$HERE/go-build.expected"
[ ! -s "$WORK/unanswered" ] || { echo "probe.sh: unanswered:" >&2; cat "$WORK/unanswered" >&2; exit 1; }

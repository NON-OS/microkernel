#!/usr/bin/env bash
# What `go build` asks of NONOS, checked on this host:
#
#   probe.sh NONOS_GO_OUT TOOLS WORK
#
# NONOS_GO_OUT is the output of build.sh, TOOLS that of build-tools.sh. The
# go tool, compiler, assembler and linker built for nonos/amd64 run under
# tools/nonos_go_probe, which stands for the kernel and the file service
# and names every call it has no answer for. WORK/store stands for the
# store: the GOROOT of TOOLS at /go, the module of hello/ at /work/hello, a
# build cache at /cache. In order:
#
#   go version                    its line must be the expected one
#   compile, link, GOARCH=riscv64 refused: built for nonos, each carries
#                                 the amd64 and arm64 back ends alone
#   go build, the kernel bound    refused: the image of the compiler is
#                                 over the 16 MiB a spawn takes
#   go build, the bound lifted    builds /work/hello/hello.elf
#   hello                         its lines must be the expected ones
#
# The standard library comes from the cache, which the go of the build
# machine fills first (the action IDs are the same); PROBE_COLD=1 leaves the
# cache empty, and the probed compiler then builds the 59 packages itself.
# The probe checks no signature: each image gets three files that only
# stand where its certificate, manifest and trailer are read.
#
# Prints what the programs print, also in WORK/output; what went unanswered
# (a call, a file operation or a service the probe has no answer for) goes
# to WORK/unanswered, the notes of the probe to WORK/notes and the most the
# store held against each of its bounds to WORK/held. Fails when the output
# is not go-build.expected, when anything went unanswered, or when the
# bounded build does not end by itself at the refused spawn of compile.elf.
# A run here predicts a booted run and is not one.
set -euo pipefail
OUT="$(cd "$1" && pwd)" TOOLS="$(cd "$2" && pwd)" WORK="$3"
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
mkdir -p "$WORK"
WORK="$(cd "$WORK" && pwd)"
STORE="$WORK/store"
# Nothing of a former run stands in for this one.
rm -rf "$STORE"
rm -f "$WORK"/*.out "$WORK"/*.report
mkdir -p "$STORE/tmp" "$STORE/cache" "$STORE/work"
cp -r "$TOOLS/nonos_amd64/go" "$STORE/go"
cp -r "$HERE/hello" "$STORE/work/hello"
find "$STORE/go" -name '*.elf' | while read -r elf; do
	for part in nonos_id_cert.bin manifest.bin zk_trailer.bin; do
		printf 'host probe: no signature\n' > "${elf%.elf}.$part"
	done
done

# The same switches the probed go gets, so the cache entries are its own.
SWITCHES="GOFLAGS=-mod=mod GOPROXY=off GOTOOLCHAIN=local CGO_ENABLED=0"
if [ -z "${PROBE_COLD:-}" ]; then
	(
		cd "$HERE/hello"
		unset GOROOT GOPATH
		# shellcheck disable=SC2086
		export GOOS=nonos GOARCH=amd64 GOCACHE="$STORE/cache" $SWITCHES
		deps="$("$OUT/go/bin/go" list -deps . | grep -v -e '^nonos.test/' -e '^unsafe$')"
		# shellcheck disable=SC2086
		"$OUT/go/bin/go" build ${NONOS_GO_JOBS:+-p "$NONOS_GO_JOBS"} $deps
	)
fi

ENVS=""
for kv in GOROOT=/go GOCACHE=/cache GOPATH=/gopath HOME=/tmp GOTMPDIR=/tmp $SWITCHES; do
	ENVS="$ENVS --env $kv"
done
probe() { # NAME SECONDS PROBE-ARGS...: output in WORK/NAME.out, report in WORK/NAME.report
	local name="$1" secs="$2"; shift 2
	# shellcheck disable=SC2086
	(cd "$ROOT/tools" && timeout "$secs" python3 -m nonos_go_probe --root "$STORE" $ENVS \
		--report "$WORK/$name.report" "$@") > "$WORK/$name.out" 2>&1
}

probe version 300 /go/bin/go version || { cat "$WORK/version.out"; exit 1; }
# Patch 0023: a compiler or linker built for nonos knows no other machine.
for t in compile link; do
	probe "$t-arch" 300 --env GOARCH=riscv64 "/go/pkg/tool/nonos_amd64/$t.elf" -V=full && rc=0 || rc=$?
	if [ "$rc" -eq 0 ] || ! grep -qx "$t: unknown architecture \"riscv64\"" "$WORK/$t-arch.out"; then
		echo "probe.sh: $t.elf built for nonos did not refuse GOARCH=riscv64" >&2
		cat "$WORK/$t-arch.out" >&2
		exit 1
	fi
done
if probe bound 900 --cwd /work/hello /go/bin/go build -p 2 -o hello.elf .; then
	echo "probe.sh: go build ran within the kernel spawn bound; the expectation is stale" >&2
	exit 1
fi
# A probe that was stopped or fell over is no refusal: go must have ended by
# itself, on the spawn of the compiler the kernel bound refuses.
BOUND='^note spawn of /go/pkg/tool/nonos_amd64/compile\.elf: an image of [0-9]* bytes is over the kernel bound'
if ! grep -q '^exit 1$' "$WORK/bound.report" || ! grep -q "$BOUND" "$WORK/bound.report" ||
	! grep -q 'fork/exec /go/pkg/tool/nonos_amd64/compile\.elf: invalid argument' "$WORK/bound.out"; then
	echo "probe.sh: the bounded go build did not end at the refused spawn of compile.elf" >&2
	tail -n 20 "$WORK/bound.out" >&2
	exit 1
fi
probe build "${PROBE_BUILD_SECONDS:-3600}" --lift-image-bound --cwd /work/hello \
	/go/bin/go build -p 2 -o hello.elf . || { tail -n 40 "$WORK/build.out"; exit 1; }
probe hello 300 --cwd /work/hello /work/hello/hello || { cat "$WORK/hello.out"; exit 1; }

cat "$WORK/version.out" "$WORK/hello.out" | tee "$WORK/output"
cat "$WORK"/*.report | grep '^unanswered ' | sort -u > "$WORK/unanswered" || true
cat "$WORK"/*.report | sed -n 's/^note //p' | sort -u > "$WORK/notes"
sed -n 's/^store //p' "$WORK/build.report" > "$WORK/held"
cmp "$WORK/output" "$HERE/go-build.expected"
[ ! -s "$WORK/unanswered" ] || { echo "probe.sh: unanswered:" >&2; cat "$WORK/unanswered" >&2; exit 1; }

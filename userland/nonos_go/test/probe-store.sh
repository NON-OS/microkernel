#!/usr/bin/env bash
# The store of probe.sh, sourced by it with STORE, TOOLS, HERE, OUT, WORK,
# RUN, FULL and BUILD set: the run RUN with the pruned tree its build reads, as
# the unpack of go-test would write it (C5 of the go run page of ADR 0006),
# and a run FULL with the whole GOROOT, whose names the runner cannot
# count whole or are past its bound. Each probe starts from a fresh store.
rm -rf "${STORE:?}" "${WORK:?}/pack" "${WORK:?}/nolink"
rm -f "${WORK:?}"/*.out "${WORK:?}"/*.report
mkdir -p "$STORE$BUILD/cache" "$STORE$BUILD/work" "$STORE$BUILD/go/src" "$STORE$RUN/child/run.0" \
	"$STORE$FULL/child/build" "$WORK/pack" "$WORK/nolink"
GOSRC="$TOOLS/nonos_amd64/go"
cp -al "$GOSRC" "$STORE$FULL/child/build/go"
(cd "$GOSRC" && tar -cf - --exclude=./src .) | tar -C "$STORE$BUILD/go" -xf -
find "$GOSRC/src" -maxdepth 1 -type f -exec cp {} "$STORE$BUILD/go/src/" \;
cp -r "$HERE/hello" "$STORE$BUILD/work/hello"
for t in compile asm link; do cp "$STORE$BUILD/go/pkg/tool/nonos_amd64/$t.elf" "$WORK/pack/"; done
cp "$WORK/pack/compile.elf" "$WORK/pack/asm.elf" "$WORK/nolink/"
# The packages hello imports, the files of each that a build for
# nonos/amd64 reads.
deps="$(cd "$HERE/hello" && GOOS=nonos GOARCH=amd64 GOFLAGS= "$OUT/go/bin/go" list -mod=readonly -deps . |
	grep -v -e '^nonos.test/' -e '^unsafe$')"
(cd "$HERE/hello" && GOOS=nonos GOARCH=amd64 GOFLAGS= "$OUT/go/bin/go" list -mod=readonly -deps \
	-f '{{if .Goroot}}{{.ImportPath}}{{range .GoFiles}} {{.}}{{end}}{{range .SFiles}} {{.}}{{end}}{{range .HFiles}} {{.}}{{end}}{{end}}' . |
	while read -r d files; do
		mkdir -p "$STORE$BUILD/go/src/$d"
		for f in $files; do cp "$GOSRC/src/$d/$f" "$STORE$BUILD/go/src/$d/"; done
	done)

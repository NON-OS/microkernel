# Sourced by build.sh once OUT and CC_NONOS are absolute. The interpreter must
# be the same bytes wherever it is built: the Nix sandbox of Linux builds in
# /build and that of macOS in a directory under /private/tmp, and a tree built
# by make sits under target/. Two things carried that directory into the
# executable:
#   - __FILE__, in every assertion and internal error of CPython and of the
#     libraries it links, since each source is compiled by its full path;
#   - the name of the compiler, which OpenSSL keeps as text for
#     `openssl version -a` (OpenSSL_version(OPENSSL_CFLAGS)).
# So every step compiles with CC_NEUTRAL, a bare name found on PATH, which
# runs CC_NONOS with $OUT mapped to one fixed directory in every file name
# compiled in. CC_NONOS itself keeps its full path.
# shellcheck shell=bash
NEUTRAL_SRC=/usr/src/nonos-cpython
mkdir -p "$OUT/cc"
printf '#!/bin/sh\nexec %q -ffile-prefix-map=%q=%s "$@"\n' "$CC_NONOS" "$OUT" "$NEUTRAL_SRC" \
	> "$OUT/cc/nonos-cc.part"
chmod +x "$OUT/cc/nonos-cc.part"
mv "$OUT/cc/nonos-cc.part" "$OUT/cc/nonos-cc"
PATH="$OUT/cc:$PATH"
CC_NEUTRAL=nonos-cc

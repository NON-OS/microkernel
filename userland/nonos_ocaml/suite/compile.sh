#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The compile and link of ocaml-test, for build.sh and check.sh:
#   bash userland/nonos_ocaml/suite/compile.sh SRC OCAMLOPT CC PACK PROGRAM [LINK_CC]
# SRC holds what tools/nonos_ocaml/wrap.py wrote; ocaml_test.ml of this
# directory is copied in and held to every warning, then each module of
# SRC/order is compiled alone with the flags its test block gives (the
# warnings of a test are not looked at, as ocamltest does not), and
# runner.c and pack.c (PACK carried inside) by the C compiler CC. OCAMLOPT
# links them with the systhreads library into PROGRAM, by its own C
# compiler or LINK_CC. The compiler output goes to SRC/compile.log.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
S="$(cd "$1" && pwd)" OPT="$2" CC="$3" PACK="$4" PROGRAM="$5"
fail() { echo "nonos_ocaml suite: $*" >&2; exit 1; }
cp "$HERE/ocaml_test.ml" "$S/"
cd "$S"
: > compile.log
"$OPT" -c -w +A-70 -warn-error +A ocaml_test.ml >> compile.log 2>&1 || { cat compile.log >&2; fail "ocaml_test.ml"; }
while read -r file flags; do
	# shellcheck disable=SC2086
	"$OPT" -c -w -a -I +unix -I +threads $flags "$file" >> compile.log 2>&1 ||
		{ tail -n 20 compile.log >&2; fail "$file did not compile"; }
done < order
for c in runner pack; do
	"$CC" -c -O2 -std=c99 -D_GNU_SOURCE -Wall -Wextra -Werror -I"$("$OPT" -where)" -I"$HERE" \
		-I"$ROOT/userland/nonos_ruby/suite" -I"$ROOT/userland/nonos_perl/suite" \
		-DOCAML_TEST_PACK="\"$PACK\"" -o "$c.o" "$HERE/$c.c" >> compile.log 2>&1 ||
		{ tail -n 20 compile.log >&2; fail "$c.c did not compile"; }
done
"$OPT" ${6:+-cc "$6"} -o "$PROGRAM" -I +unix -I +threads unix.cmxa threads.cmxa ocaml_test.cmx \
	$(cut -d' ' -f1 order | sed 's/\.ml$/.cmx/') runner.o pack.o >> compile.log 2>&1 ||
	{ tail -n 20 compile.log >&2; fail "$PROGRAM did not link"; }

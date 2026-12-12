# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify
# it under the terms of the GNU Affero General Public License as published by
# the Free Software Foundation, either version 3 of the License, or
# (at your option) any later version.
#
# This program is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
# GNU Affero General Public License for more details.
#
# You should have received a copy of the GNU Affero General Public License
"""The OCaml sources of ocaml-test, written from the case list and the
pinned tree into OUT: each run case DIR/NAME.ml as module(DIR/NAME.ml),
its text unchanged inside the body of a functor F (applied once for each
run of the case, so its top level runs then and not when the program
starts), after a prelude that gives it the exit and at_exit of the runner
(userland/nonos_ocaml/suite/ocaml_test.ml) and, for `include testing`, a
Testing module of its own; testing.ml of testsuite/lib wrapped the same
way; ocaml_test_cases.ml, which registers the run of case I for the C
runner; and order, one line a module to compile, in link order, with its
ocamlopt flags.

    python3 -m nonos_ocaml.wrap OUT --tree TREE --cases CASES"""

import argparse
import os
import re
import sys

from . import spec

PRELUDE = "let exit = Ocaml_test.exit\nlet at_exit = Ocaml_test.at_exit;;\n"
TESTING = "ocaml_test_testing"


def module(name):
    """The module file of the case NAME: t_ and its path, letters, digits
    and _ alone."""
    return "t_" + re.sub(r"[^a-z0-9_]", "_", name[:-3].lower()) + ".ml"


def wrapped(name, text, testing, sealed=True):
    """The module of the file NAME: a case seals its functor, so nothing it
    defines is seen outside; Testing is opened by the cases."""
    head = PRELUDE
    if testing:
        head += f"module Testing = {TESTING.capitalize()}.F (struct end);;\n"
    seal = " : sig end" if sealed else ""
    return (f"module F (_ : sig end){seal} = struct\n{head}"
            f"# 1 \"{name}\"\n{text}\nend\n")


def runs(cases_text):
    """The NAMEs of the run lines of a case list."""
    return [l.split()[1] for l in cases_text.splitlines() if l.startswith("run ")]


def write(out, tree, names):
    base = os.path.join(tree, "testsuite")
    os.makedirs(out, exist_ok=True)
    order = []

    def put(file, text, flags=()):
        with open(os.path.join(out, file), "w", encoding="utf-8") as f:
            f.write(text)
        order.append(" ".join([file, *flags]))

    with open(os.path.join(base, "lib", "testing.ml"), encoding="utf-8") as f:
        put(TESTING + ".ml", wrapped("lib/testing.ml", f.read(), False, False))
    calls = []
    for name in names:
        with open(os.path.join(base, "tests", name), encoding="utf-8", errors="replace") as f:
            text = f.read()
        testing = re.search(r"\binclude\s+testing\b", spec.block(text)) is not None
        m = module(name)
        put(m, wrapped(name, text, testing), spec.spec(text))
        calls.append(f"  (fun () -> let module M = {m[:-3].capitalize()}.F (struct end) in ());")
    put("ocaml_test_cases.ml", "let cases = [|\n" + "\n".join(calls) +
        "\n|]\n\nlet () = Ocaml_test.register cases\n")
    with open(os.path.join(out, "order"), "w", encoding="utf-8") as f:
        f.write("\n".join(order) + "\n")
    return len(names)


def main(argv=None):
    ap = argparse.ArgumentParser(prog="nonos_ocaml.wrap", description=__doc__.split("\n\n")[0])
    ap.add_argument("out")
    ap.add_argument("--tree", required=True, help="the OCaml source tree of the pinned release")
    ap.add_argument("--cases", required=True, help="userland/nonos_ocaml/suite/cases.txt")
    a = ap.parse_args(argv)
    try:
        with open(a.cases, encoding="utf-8") as f:
            n = write(a.out, a.tree, runs(f.read()))
    except (spec.Refused, OSError) as e:
        print(f"nonos_ocaml.wrap: {e}", file=sys.stderr)
        return 1
    print(f"nonos_ocaml.wrap: {n} cases to {a.out}")
    return 0


if __name__ == "__main__":
    sys.exit(main())

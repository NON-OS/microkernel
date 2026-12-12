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
"""The cases of ocaml-test: every test of DIRS under testsuite/tests of
the pinned release (a .ml file with a test block), in the order of their
paths, each either run, or left out with its reason: its block asks for
more than ocaml-test does (spec.py), its text needs what one NONOS program
of the build machine cannot give it (NEEDS: another process, the files of
its test directory, its own arguments, a signal from outside, a library
not linked, its own path), or LEFT names it with the reason the run on the
build machine showed.

    python3 -m nonos_ocaml.select TREE > userland/nonos_ocaml/suite/cases.txt"""

import os
import re
import sys

from . import spec

DIRS = ("array-functions", "basic", "basic-float", "basic-io", "basic-io-2",
        "basic-manyargs", "basic-modules", "basic-more", "basic-private",
        "compaction", "effect-syntax", "effects", "exotic-syntax",
        "extension-constructor", "float-unboxing", "fma", "generalized-open",
        "int64-unboxing", "lazy", "letrec-compilation", "lib-arg", "lib-array",
        "lib-atomic", "lib-bigarray", "lib-bool", "lib-buffer", "lib-bytes",
        "lib-bytes-utf", "lib-char", "lib-digest", "lib-domain", "lib-dynarray",
        "lib-either", "lib-filename", "lib-float", "lib-floatarray", "lib-format",
        "lib-fun", "lib-hashtbl", "lib-int", "lib-int32", "lib-int64", "lib-lazy",
        "lib-list", "lib-marshal", "lib-nativeint", "lib-obj", "lib-option",
        "lib-pair", "lib-pqueue", "lib-printf", "lib-queue", "lib-random",
        "lib-result", "lib-scanf", "lib-seq", "lib-set", "lib-stack",
        "lib-stdlabels", "lib-string", "lib-sync", "lib-sys", "lib-systhreads",
        "lib-uchar", "local-functions", "match-exception", "memory-model", "misc",
        "misc-kb", "misc-unsafe", "parallel", "prim-bigstring", "prim-bswap",
        "prim-revapply", "runtime-objects", "statmemprof", "syntactic-arity",
        "tmc", "translprim", "weak-ephe-final")

NEEDS = (
    (r"\bUnix\b|\bSys\.command\b", "starts a process or calls the unix library"),
    (r"\b(open_(in|out)\w*|(In|Out)_channel\.(open|with_open)\w*|Filename\.temp_\w+|"
     r"Sys\.(remove|rename|file_exists|is_directory|readdir|mkdir|rmdir|chdir|getcwd)|"
     r"Scanning\.(open_in|from_file)\w*)\b", "opens files of its test directory, not carried"),
    (r"\bSys\.(argv|executable_name)\b", "reads its own arguments or program name"),
    (r"\b(Stdlib\.(exit|at_exit)|do_at_exit)\b", "calls the exit of Stdlib, which ends the program"),
    (r"\bSys\.(signal|set_signal|sig\w+)\b|\bThread\.sigmask\b", "takes a signal"),
    (r"__(FILE|MODULE|LOC|POS|FUNCTION)__|\bPrintexc\.(record_backtrace|print_backtrace|"
     r"get_backtrace|get_callstack|get_raw_backtrace)\b|\bRuntime_events\b|\bDynlink\b",
     "prints its own file, module path or backtrace, which the wrapping changes"),
)

# Tests that pass under ocamltest and not in one program, with the reason the
# run on the build machine (userland/nonos_ocaml/suite/host.sh) showed.
ALLOC = "counts the words its code allocates, which the functor around it changes"
LEFT = {
    "basic/pr7253.ml": "sets the handler of an uncaught exception of the program, which outlives a case",
    "effects/reperform.ml": "prints the path of its own exception, which the wrapping changes",
    "lib-sys/opaque.ml": ALLOC,
    "statmemprof/exception_comballoc.ml": ALLOC,
    "statmemprof/restart.ml": "prints the number of a domain, which counts the domains of the cases before it",
}


def candidates(tree):
    """(DIR/NAME.ml, text) for every file of DIRS with a test block."""
    base = os.path.join(tree, "testsuite", "tests")
    for d in DIRS:
        for f in sorted(os.listdir(os.path.join(base, d))):
            path = os.path.join(base, d, f)
            if not f.endswith(".ml") or not os.path.isfile(path):
                continue
            with open(path, encoding="utf-8", errors="replace") as h:
                text = h.read()
            if spec.HEAD.search(text):
                yield f"{d}/{f}", text


def reason(name, text):
    """Why NAME is left out, or None for a case."""
    if name in LEFT:
        return LEFT[name]
    try:
        spec.spec(text)
    except spec.Refused as e:
        return f"its test block asks for more than a run: {e}"
    for pattern, why in NEEDS:
        if re.search(pattern, text):
            return why
    return None


def cases(tree):
    """(NAME, reason or None) for every test of DIRS, in order."""
    return [(name, reason(name, text)) for name, text in candidates(tree)]


def written(tree):
    lines = ["# The cases of ocaml-test (tools/nonos_ocaml/select.py made this list):",
             "#   run NAME           a test of testsuite/tests, a module of the program",
             "#   skip NAME REASON   a test ocaml-test leaves out, with the reason"]
    for name, why in cases(tree):
        lines.append(f"run {name}" if why is None else f"skip {name} {why}")
    return "\n".join(lines) + "\n"


if __name__ == "__main__":
    sys.stdout.write(written(sys.argv[1]))

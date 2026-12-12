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
"""The test block of a testsuite test of the OCaml release, `(* TEST ...
*)` at its head, read in the language of ocamltest: items between `;`,
blocks in braces. A test ocaml-test runs is one whose block asks for no
more than compiling the file alone with ocamlopt, running it and holding
its output to the reference file: no item at all, `native` (with or
without `bytecode`), conditions this build meets, the systhreads library,
the testing library of testsuite/lib, and compiler flags from FLAGS. spec() gives the ocamlopt flags of such a
test, or raises Refused with the reason it is left out."""

import re

# Conditions of ocamltest that hold for the cross compiler of build.sh:
# POSIX threads, no Windows, no ThreadSanitizer, no flambda, the flat float
# array of the default configure, a native compiler.
HOLDS = {"hassysthreads", "not-target-windows", "not-windows", "no-tsan",
         "no-flambda", "flat-float-array", "native-compiler"}
# Flags of ocamlopt a case may carry: they change how the file is typed or
# compiled, never what it is linked with (every case is linked with the
# systhreads library, which `include systhreads` asks for). -O2 and -O3 only tune flambda, which
# this build has not, and are dropped.
FLAGS = {"-unsafe", "-g", "-rectypes", "-principal", "-strict-sequence",
         "-no-strict-sequence", "-nolabels", "-safe-string", "-strict-formats",
         "-no-strict-formats", "-short-paths", "-alert", "-w", "-warn-error",
         "-inline", "-O2", "-O3"}
TAKES = {"-w", "-warn-error", "-alert", "-inline"}
DROPPED = {"-O2", "-O3"}

HEAD = re.compile(r"\(\*\s*TEST\b")
SETTING = re.compile(r'^(flags|ocamlopt_flags)\s*(\+?=)\s*"([^"]*)"$')


class Refused(Exception):
    pass


def block(text):
    """The text of the test block, its own comments left out (comments of
    OCaml nest), or Refused when the file has none."""
    m = HEAD.search(text)
    if not m:
        raise Refused("no test block")
    out, depth, i = [], 1, m.end()
    while depth:
        if i >= len(text):
            raise Refused("a test block with no end")
        two = text[i:i + 2]
        if two in ("(*", "*)"):
            depth += 1 if two == "(*" else -1
            i += 2
            continue
        if depth == 1:
            out.append(text[i])
        i += 1
    return "".join(out)


def flags(value):
    """The flags of a `flags = "..."` value, held to FLAGS."""
    out, words = [], value.split()
    i = 0
    while i < len(words):
        w = words[i]
        if w not in FLAGS:
            raise Refused(f"the flag {w}")
        if w in TAKES:
            if i + 1 == len(words):
                raise Refused(f"the flag {w} with no value")
            out += [w, words[i + 1]]
            i += 2
            continue
        if w not in DROPPED:
            out.append(w)
        i += 1
    return out


def spec(text):
    """The ocamlopt flags of a test whose block ocaml-test runs."""
    body = block(text)
    given, actions = {"flags": [], "ocamlopt_flags": []}, set()
    for item in re.split(r"[;{}]", body):
        item = " ".join(item.split())
        if not item or item in HOLDS:
            continue
        if item in ("native", "bytecode"):
            actions.add(item)
        elif item in ("include systhreads", "include testing"):
            continue
        elif SETTING.match(item):
            key, op, value = SETTING.match(item).groups()
            given[key] = (given[key] if op == "+=" else []) + flags(value)
        else:
            raise Refused(f"`{item[:40]}`")
    if actions and "native" not in actions:
        raise Refused("bytecode alone")
    return given["flags"] + given["ocamlopt_flags"]

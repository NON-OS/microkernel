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
# along with this program. If not, see <https://www.gnu.org/licenses/>.
"""The REQUIRES, UNSUPPORTED and XFAIL lines of a test of test/embedded,
read as lit reads them for the build of swift-embedded-test: an x86_64
Linux target with the embedded standard library of the pinned compiler.
A feature not in HELD is not held, so a test that asks for one is a skip."""

import re

# The lit features the build meets: the pinned compiler, its optimised
# embedded standard library, the experimental features it was built with,
# no address sanitizer, and the OS and CPU of the target.
HELD = frozenset([
    "swift_in_compiler", "executable_test", "optimized_stdlib", "no_asan",
    "swift_feature_Embedded", "swift_feature_Extern",
    "swift_feature_SymbolLinkageMarkers", "OS=linux-gnu", "CPU=x86_64",
])

TOKEN = re.compile(r"\s*(\|\||&&|!|\(|\)|[A-Za-z0-9_=.+-]+)")


def tokens(text):
    out, at = [], 0
    while at < len(text.rstrip()):
        m = TOKEN.match(text, at)
        if not m:
            raise ValueError(f"not a lit expression: {text!r}")
        out.append(m.group(1))
        at = m.end()
    return out


def value(text):
    """The truth of one lit expression of ||, &&, ! and parentheses."""
    toks = tokens(text)

    def either(i):
        v, i = both(i)
        while i < len(toks) and toks[i] == "||":
            w, i = both(i + 1)
            v = v or w
        return v, i

    def both(i):
        v, i = one(i)
        while i < len(toks) and toks[i] == "&&":
            w, i = one(i + 1)
            v = v and w
        return v, i

    def one(i):
        if i >= len(toks):
            raise ValueError(f"a lit expression ends early: {text!r}")
        if toks[i] == "!":
            v, i = one(i + 1)
            return not v, i
        if toks[i] == "(":
            v, i = either(i + 1)
            if i >= len(toks) or toks[i] != ")":
                raise ValueError(f"an unclosed parenthesis: {text!r}")
            return v, i + 1
        if toks[i] in ("||", "&&", ")"):
            raise ValueError(f"an operator out of place: {text!r}")
        return toks[i] in HELD, i + 1

    v, i = either(0)
    if i != len(toks):
        raise ValueError(f"text after a lit expression: {text!r}")
    return v


def unmet(lines):
    """None when every REQUIRES holds and no UNSUPPORTED or XFAIL does;
    else the reason the test is left out."""
    for line in lines:
        m = re.match(r"//\s*(REQUIRES|UNSUPPORTED|XFAIL):(.*)$", line)
        if not m:
            continue
        kind, rest = m.group(1), m.group(2)
        for part in rest.split(","):
            part = part.strip()
            if not part:
                continue
            held = part == "*" or value(part)
            if kind == "REQUIRES" and not held:
                return f"it requires {part}, which the build does not meet"
            if kind != "REQUIRES" and held:
                return f"it is {kind.lower()} on {part}"
    return None

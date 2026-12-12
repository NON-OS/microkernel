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
"""A .phpt file of the PHP test suite read as run-tests.php of the pinned
release reads it, and its expectation made into the form php-test holds
the output to (userland/nonos_php/suite/compare.h)."""

import re

# A line ends at a newline alone, as fgets reads it. A section starts on
# a line that starts with --NAME--; the rest of that line is not part of
# it. FILE ends at a line ===DONE===, kept.
LINE = re.compile(rb"[^\n]*\n|[^\n]+$")
HEAD = re.compile(rb"^--([_A-Z]+)--")
DONE = re.compile(rb"^===DONE===\s*$")

# preg_quote with the delimiter /, as run-tests.php calls it.
QUOTED = set(b".\\+*?[^]$(){}=!<>|:-#/")

# The %-codes of an EXPECTF section, after quoting (expectf_to_regex of
# run-tests.php); %e is the directory separator of NONOS and Linux.
CODES = {
    b"%e": b"\\/",
    b"%s": b"[^\\r\\n]+",
    b"%S": b"[^\\r\\n]*",
    b"%a": b".+",
    b"%A": b".*",
    b"%w": b"\\s*",
    b"%i": b"[+-]?\\d+",
    b"%d": b"\\d+",
    b"%x": b"[0-9a-fA-F]+",
    b"%f": b"[+-]?(?:\\d+|(?=\\.\\d))(?:\\.\\d+)?(?:[Ee][+-]?\\d+)?",
    b"%c": b".",
    b"%0": b"\\x00",
}
CODE = re.compile(b"|".join(re.escape(k) for k in CODES))


class Malformed(Exception):
    pass


def sections(data):
    """{NAME: bytes} of a .phpt, every line kept with its line end."""
    if not data.startswith(b"--TEST--"):
        raise Malformed("it does not start with --TEST--")
    out, name, done = {}, None, False
    for line in LINE.findall(data):
        head = HEAD.match(line)
        if head:
            name = head.group(1).decode("ascii")
            if out.get(name):
                raise Malformed(f"section {name} twice")
            out[name], done = b"", False
            continue
        if not done:
            out[name] += line
        if name in ("FILE", "FILEEOF") and DONE.match(line):
            done = True
    return out


def preg_quote(text):
    out = bytearray()
    for b in text:
        if b == 0:
            out += b"\\000"
        else:
            if b in QUOTED:
                out += b"\\"
            out.append(b)
    return bytes(out)


def expectf_to_regex(wanted):
    """The pattern run-tests.php makes of an EXPECTF section: quoted, but
    for the %r...%r parts, then each %-code replaced."""
    wanted = wanted.replace(b"\r\n", b"\n")
    out, at = b"", 0
    while at < len(wanted):
        start = wanted.find(b"%r", at)
        end = wanted.find(b"%r", start + 2) if start >= 0 else -1
        if start < 0 or end < 0:
            start = end = len(wanted)
        out += preg_quote(wanted[at:start])
        if end > start:
            out += b"(" + wanted[start + 2:end] + b")"
        at = end + 2
    return CODE.sub(lambda m: CODES[m.group(0)], out)


def trim(text):
    """trim() of PHP: spaces, tabs, line ends, NUL and vertical tabs."""
    return text.strip(b" \t\n\r\0\x0b")


def expectation(secs):
    """(kind, text): EXPECT and its trimmed text, or RE and the pattern of
    EXPECTF or EXPECTREGEX, which the output, trimmed, must match whole."""
    kinds = [k for k in ("EXPECT", "EXPECTF", "EXPECTREGEX") if k in secs]
    if len(kinds) != 1:
        raise Malformed("not one EXPECT, EXPECTF or EXPECTREGEX section")
    text = trim(secs[kinds[0]]).replace(b"\r\n", b"\n")
    if kinds[0] == "EXPECT":
        return "EXPECT", text
    return "RE", expectf_to_regex(text) if kinds[0] == "EXPECTF" else text

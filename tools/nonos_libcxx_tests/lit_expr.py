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
"""the boolean expressions of lit, as libc++'s UNSUPPORTED, XFAIL and REQUIRES
lines write them: &&, ||, !, parentheses, true and false, and identifiers
whose {{...}} parts are regular expressions matched against a feature."""

import re

TOKEN = re.compile(r"\s*([()]|&&|\|\||!|(?:[-+=._a-zA-Z0-9]+|\{\{.+?\}\})+)")


class Error(ValueError):
    pass


def tokens(text):
    at, out = 0, []
    while at < len(text):
        if not text[at:].strip():
            break
        m = TOKEN.match(text, at)
        if not m:
            raise Error(f"cannot read {text[at:]!r}")
        out.append(m.group(1))
        at = m.end()
    return out


def matches(ident, features):
    if ident == "true":
        return True
    if ident == "false":
        return False
    parts = re.split(r"(\{\{.+?\}\})", ident)
    rx = "".join(f"({p[2:-2]})" if p.startswith("{{") else re.escape(p) for p in parts)
    return any(re.fullmatch(rx, f) for f in features)


def evaluate(text, features):
    """The value of one expression under `features`."""
    toks = tokens(text)
    pos = 0

    def peek():
        return toks[pos] if pos < len(toks) else None

    def take():
        nonlocal pos
        if pos >= len(toks):
            raise Error(f"{text!r} ends early")
        pos += 1
        return toks[pos - 1]

    def atom():
        t = take()
        if t == "!":
            return not atom()
        if t == "(":
            v = either()
            if take() != ")":
                raise Error(f"{text!r}: no closing parenthesis")
            return v
        if t in ("&&", "||", ")"):
            raise Error(f"{text!r}: {t} where a name goes")
        return matches(t, features)

    def both():
        v = atom()
        while peek() == "&&":
            take()
            v = atom() and v
        return v

    def either():
        v = both()
        while peek() == "||":
            take()
            v = both() or v
        return v

    v = either()
    if peek() is not None:
        raise Error(f"{text!r}: {peek()} left over")
    return v

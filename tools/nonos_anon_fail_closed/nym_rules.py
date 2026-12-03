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

"""net.nym failing closed. A mixnet socket whose net.nym open fails (net.nym
unavailable: no gateway, E_NO_GATEWAY, or any error from nym::open) ends
that request. It never becomes a direct connection, which names this machine
to whoever it reaches. The answer to a failed open is read where it is
given: the Err or wildcard arms of a match on the open, the fallback of an
or_else or unwrap_or_else chained to it, and the else of an if let on it."""

import re

from .rules import built
from .rust import _close, _split_arms, line_of

NYM_OPEN = re.compile(r"\b(connect_nym|nym::open)\s*\(")
DIRECT = re.compile(r"\b(pending::start|Kind::Stream|connect_direct|direct_connect|"
                    r"(Route|Way|Network|Path|Phase|Proxy|Rail)::Direct)\b")
FALLBACK = re.compile(r"\.\s*(or_else|unwrap_or_else)\s*\(")


def _found(code, at, text, how):
    gone = DIRECT.search(built(text))
    return [(line_of(code, at), f"a failed net.nym open {how} {gone.group(0)}")] if gone else []


def nym_failure_stays_closed(code):
    out = []
    for m in re.finditer(r"\bmatch\b|\bif\s+let\b", code):
        brace = code.find("{", m.end())
        if brace < 0 or not NYM_OPEN.search(code[m.end():brace]):
            continue
        end = _close(code, brace)
        if m.group(0) == "match":
            for pattern, expression, at in _split_arms(code, brace + 1, end - 1):
                if pattern.strip().startswith(("Err", "_")):
                    out += _found(code, at, expression, "answers")
        else:
            rest = code[end:].lstrip()
            if rest.startswith("else"):
                at = end + code[end:].index("else")
                out += _found(code, at, code[at:_close(code, code.index("{", at))], "falls to")
    for m in NYM_OPEN.finditer(code):
        stop = code.find(";", m.end())
        chain = FALLBACK.search(code, m.end(), stop if stop >= 0 else len(code))
        if chain:
            out += _found(code, chain.start(), code[chain.start():stop], "falls back to")
    return out

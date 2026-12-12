#!/usr/bin/env python3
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
"""One gate from a predicate body, or from the parts of a cap table arm.
Read by check_syscall_caps.

An arm with no `|` and no `!` is the union of what its parts need. An arm
holding a `|` or a `!`, whatever the number of predicates in it, is read only
in one shape: `caps.can_a() || caps.can_b()`, each predicate one capability,
nothing else in the arm, read as any one of them. Every other such arm is
refused, never read as the nearest gate it resembles, save the MkAppLaunch arm
named in AUDITED_ELSEWHERE, read as AppInstall here and as its launchers by
cap_audit_launch.py. A predicate body joined by `||` is any-of only when each
side is one `self.grants(Capability::X)`, else it is mixed and refused. A
body holding a `!` is NEGATED: read as all of its capabilities alone, never
inside an or. An or arm must end in its comma, so an arm a comment cuts short
is refused.
"""
import re

OPEN = ("all", frozenset({"valid_token"}))
CANNOT = "combines gates the ABI cannot express"
NOT_PLAIN = "holds a | or a ! outside a plain or of capability checks"
NOT_SINGLE = "joins by || a predicate that is not one capability"
ONE_PRED = r"caps\.can_\w+\(\)"
OR_RE = re.compile(rf"{ONE_PRED}(?:\s*\|\|\s*{ONE_PRED})+")
TAIL_RE = re.compile(r"\s*,(?:\s*_\s*=>\s*return\s+None\s*,)?\s*\Z")
GRANTS = r"self\.grants\(Capability::\w+\)(?:\s*\|\|\s*self\.grants\(Capability::\w+\))+"
PRED_OR_RE = re.compile(rf"{GRANTS}|\({GRANTS}\)\s*&&\s*self\.is_valid\(\)")
NEGATED = "negated"
AUDITED_ELSEWHERE = {"caps.can_app_install() || (caps.is_valid() && launcher)"}


def gate(caps, joined_by_or):
    """A set of capabilities as the ABI would publish it."""
    if not caps:
        return OPEN
    if len(caps) == 1 or not joined_by_or:
        return ("all", frozenset(caps))
    return ("any", frozenset(caps))


def predicate(body, caps):
    """The gate of one `can_x` body naming `caps`; mixed when it is not one."""
    if "||" in body and not PRED_OR_RE.fullmatch(body.strip()):
        return ("mixed", frozenset(caps))
    if "!" in body:
        return (NEGATED, frozenset(caps))
    return gate(caps, "||" in body)


def combine(parts, expr):
    """(gate, None) for an arm the ABI can publish, else (None, the reason)."""
    body = " ".join(TAIL_RE.sub("", expr, count=1).split())
    if "|" in body or "!" in body:
        if not TAIL_RE.search(expr):
            return None, NOT_PLAIN
        if body in AUDITED_ELSEWHERE and len(parts) == 1:
            return parts[0], None
        return any_of(parts, body)
    parts = [("all", c) if k == NEGATED else (k, c) for k, c in parts]
    if not parts:
        return OPEN, None
    if len(parts) == 1:
        return (None, CANNOT) if parts[0][0] == "mixed" else (parts[0], None)
    if any(kind != "all" for kind, _ in parts):
        return None, CANNOT
    return ("all", frozenset().union(*(s for _, s in parts))), None


def any_of(parts, body):
    """The any-of gate of `caps.can_a() || caps.can_b()`, or why it is not one."""
    if not OR_RE.fullmatch(body) or len(parts) != len(re.findall(ONE_PRED, body)):
        return None, NOT_PLAIN
    names = set()
    for kind, caps in parts:
        if kind != "all" or len(caps) != 1 or caps == OPEN[1] or caps & names:
            return None, NOT_SINGLE
        names |= caps
    return ("any", frozenset(names)), None

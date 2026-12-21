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
"""Every licence the bill of materials names is one deny.toml allows.

cargo deny reads the root lock alone, so a crate that only a capsule, a
tool or the loader builds could carry any licence at all. The bill lists
every crate with the licence its manifest declares (licences.py); this
holds each to the allow list: an OR needs one allowed side, an AND both.

    python3 -m nonos_sbom.allowed BOM DENY_TOML
"""

import json
import re
import sys
import tomllib

TOKEN = re.compile(r"\(|\)|[^\s()]+")


class ExprError(ValueError):
    pass


def allowed(expr, allow):
    """True when the SPDX expression is satisfied by the allowed ids. The
    old slash form (MIT/Apache-2.0) reads as OR, as cargo reads it."""
    toks = TOKEN.findall(expr.replace("/", " OR "))
    pos = 0

    def atom():
        nonlocal pos
        if pos >= len(toks):
            raise ExprError(f"{expr!r}: ends too soon")
        t = toks[pos]
        pos += 1
        if t == "(":
            v = disj()
            if pos >= len(toks) or toks[pos] != ")":
                raise ExprError(f"{expr!r}: no closing parenthesis")
            pos += 1
            return v
        if t in (")", "AND", "OR", "WITH"):
            raise ExprError(f"{expr!r}: {t} where a licence belongs")
        if pos < len(toks) and toks[pos] == "WITH":
            if pos + 1 >= len(toks):
                raise ExprError(f"{expr!r}: WITH names no exception")
            t = f"{t} WITH {toks[pos + 1]}"
            pos += 2
        return t in allow

    def conj():
        nonlocal pos
        v = atom()
        while pos < len(toks) and toks[pos] == "AND":
            pos += 1
            v = atom() and v
        return v

    def disj():
        nonlocal pos
        v = conj()
        while pos < len(toks) and toks[pos] == "OR":
            pos += 1
            v = conj() or v
        return v

    v = disj()
    if pos != len(toks):
        raise ExprError(f"{expr!r}: {toks[pos]} left over")
    return v


def refused(bom, allow):
    """name version: expression, for each component whose licence is not allowed."""
    out = []
    for c in bom.get("components", []):
        for lic in c.get("licenses", []):
            expr = lic.get("expression") or lic.get("license", {}).get("name", "")
            try:
                ok = allowed(expr, allow)
            except ExprError as e:
                out.append(f"{c['name']} {c.get('version', '')}: {e}")
                continue
            if not ok:
                out.append(f"{c['name']} {c.get('version', '')}: {expr}")
    return sorted(set(out))


def main(argv):
    if len(argv) != 3:
        sys.exit(__doc__)
    with open(argv[1], encoding="utf-8") as f:
        bom = json.load(f)
    with open(argv[2], "rb") as f:
        allow = set(tomllib.load(f).get("licenses", {}).get("allow", []))
    bad = refused(bom, allow)
    for line in bad:
        print(f"licence not allowed by deny.toml: {line}")
    if bad:
        return 1
    print(f"ok every licence in the bill of materials is one deny.toml allows ({len(allow)} allowed)")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))

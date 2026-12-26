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

A part that is never linked into NONOS code, a program the Linux
personality runs, data it reads, firmware a card runs or a tool of the
build machine, may instead be named in beside.json with the exact licence
the bill gives it. A part not named there is refused, and so is one named
there whose licence is no longer the one written beside its name. Each
entry says where the image carries its licence text and the record of its
source, and each such path must be one the store (tools/nix/store.json) or
the firmware directory (tools/nix/firmware.json) carries.

    python3 -m nonos_sbom.allowed BOM DENY_TOML [BESIDE STORE_JSON FIRMWARE_JSON]
"""

import fnmatch
import json
import os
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


def beside_entry(component, beside):
    """The entry of beside.json that names this component, by name and type, or None."""
    for e in beside:
        if fnmatch.fnmatchcase(component["name"], e["name"]) and component.get("type") == e["type"]:
            return e
    return None


def refused(bom, allow, beside=(), used=None):
    """name version: expression, for each component whose licence is not
    allowed and that beside.json does not name with that very licence. The
    entries that named one are added to `used`."""
    out = []
    for c in bom.get("components", []):
        for lic in c.get("licenses", []):
            expr = lic.get("expression") or lic.get("license", {}).get("name", "")
            try:
                ok = allowed(expr, allow)
            except ExprError as e:
                out.append(f"{c['name']} {c.get('version', '')}: {e}")
                continue
            if ok:
                continue
            entry = beside_entry(c, beside)
            if entry is None:
                out.append(f"{c['name']} {c.get('version', '')}: {expr}")
            elif entry["licence"] != expr:
                out.append(f"{c['name']} {c.get('version', '')}: {expr}, and beside.json names it under "
                           f"{entry['licence']}: read its terms again")
            elif used is not None:
                used.add(id(entry))
    return sorted(set(out))


KINDS = {"program", "data", "firmware", "build tool", "not in the image"}


def carried(store, firmware):
    """Every path the image carries: the store's, and the firmware directory's on the boot medium."""
    paths = {e["path"] for g in store.values() if isinstance(g, list) for e in g}
    return paths | {f"EFI/nonos/firmware/mediatek/{os.path.basename(f['path'])}" for f in firmware["files"]}


def beside_problems(beside, store, firmware, used):
    """What is wrong with beside.json itself: an entry with no reason or of
    no known kind, a part in the image whose licence text or source record
    the image does not carry, a part not in the image that names one, and an
    entry the bill no longer needs."""
    out, paths = [], carried(store, firmware)
    for e in beside:
        who = f"beside.json {e['name']} ({e['type']})"
        if e.get("kind") not in KINDS:
            out.append(f"{who}: kind {e.get('kind')!r} is not one of {sorted(KINDS)}")
        if not e.get("why", "").strip():
            out.append(f"{who}: no reason it may ship beside AGPL code")
        inside = e.get("kind") in ("program", "data", "firmware")
        if inside and not e["text"] and not e.get("no_text", "").strip():
            out.append(f"{who}: in the image, and names neither its licence text nor why it needs none")
        if not inside and (e["text"] or e["source"] or e.get("ships")):
            out.append(f"{who}: not in the image, yet names a place in it")
        for path in e["text"] + ([e["source"]] if e["source"] else []):
            if path not in paths:
                out.append(f"{who}: {path} is not a path the image carries")
        if id(e) not in used:
            out.append(f"{who}: names no part the bill refuses under deny.toml; take it out")
    return out


def load(path):
    with open(path, encoding="utf-8") as f:
        return json.load(f)


def main(argv):
    if len(argv) not in (3, 6):
        sys.exit(__doc__)
    bom = load(argv[1])
    with open(argv[2], "rb") as f:
        allow = set(tomllib.load(f).get("licenses", {}).get("allow", []))
    beside, used = (load(argv[3])["parts"], set()) if len(argv) == 6 else ([], set())
    bad = refused(bom, allow, beside, used)
    for line in bad:
        print(f"licence not allowed by deny.toml: {line}")
    problems = beside_problems(beside, load(argv[4]), load(argv[5]), used) if beside else []
    for line in problems:
        print(line)
    if bad or problems:
        return 1
    print(f"ok every licence in the bill of materials is one deny.toml allows ({len(allow)} allowed), "
          f"or one beside.json names for a part never linked into NONOS code ({len(beside)} entries)")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))

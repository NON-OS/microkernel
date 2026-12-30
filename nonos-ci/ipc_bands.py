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
"""Every pair in which a High-band capsule names a Normal-band service, the
place each is named, and the judgement of each in ipc_bands.toml.

A High program that waits on a Normal one waits behind every runnable
Normal program: driver.usb_msc0 waited on driver.xhci0 that way, past its
bound, and let a stick go. The High band is read from the kernel
(capsule_spawn/runner/install/priority.rs, priority_vm.rs and the
registry tables it uses); the names each capsule's code uses come from
ipc_peers.py. Each pair needs a row: `bounded`, naming each constant that
bounds its waits, defined above zero in the file named and used there or
in a crate the caller reaches; or `never-waits`, saying why no call of the
pair waits on the callee. A pair with no row, a row with no pair, a bound
that is gone or zero, and a name of `never_high` that is High all fail:
nothing that verifies, hashes, decodes or proves goes High, as a High
program that computes long starves the desktop.

    python3 nonos-ci/ipc_bands.py           check
    python3 nonos-ci/ipc_bands.py --list    each pair, its judgement and its places
"""
import json
import os
import re
import sys
import tomllib

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)

import ipc_peers  # noqa: E402
from ipc_peers_reach import rs_files  # noqa: E402

TABLE = "nonos-ci/ipc_bands.toml"
INSTALL = "src/kernel_core/process_spawn/capsule_spawn/runner/install"
BAND_FILES = (INSTALL + "/priority.rs", INSTALL + "/priority_vm.rs")
REGISTRY = ("src/services/registry/displays.rs", "src/services/registry/nics.rs",
            "src/services/registry/usb_hosts.rs")
CONST_ARRAY = re.compile(r"const\s+[A-Z_]+\s*:\s*\[&str;\s*\d+\]\s*=\s*\[(.*?)\];", re.S)
NAME = re.compile(r'"([a-z][a-z0-9_.]*)"')
VERDICTS = ("bounded", "never-waits")


def read(path, mode="r"):
    with open(path, mode, **({} if "b" in mode else {"errors": "replace"})) as f:
        return f.read()


def high(root="."):
    """The names the kernel starts in the High band: each name of a band
    array of priority.rs and priority_vm.rs, and each driver name of the
    registry tables (displays, NICs, USB hosts) for_capsule reads."""
    out = set()
    for rel in BAND_FILES:
        text = ipc_peers.COMMENT.sub(b"", read(os.path.join(root, rel), "rb")).decode()
        for body in CONST_ARRAY.findall(text):
            out |= set(NAME.findall(body))
    for rel in REGISTRY:
        text = ipc_peers.COMMENT.sub(b"", read(os.path.join(root, rel), "rb")).decode()
        out |= {n for n in NAME.findall(text) if n.startswith("driver.")}
    return out


def caller(entry, band):
    """The High name a capsule runs under, or None."""
    mine = sorted(ipc_peers.own(entry) & band)
    return mine[0] if mine else None


def crates(entry):
    found = set()
    ipc_peers.path_deps(entry["dir"], found)
    return sorted(found)


def places(entry, name):
    """file:line of each place the code of `entry` names `name`."""
    out, quoted = [], ('"%s"' % name).encode()
    for c in crates(entry):
        for path in sorted(rs_files(os.path.join(c, "src"))):
            for i, line in enumerate(read(path, "rb").splitlines(), 1):
                if quoted in line and not line.lstrip().startswith((b"//", b"*", b"/*")):
                    out.append("%s:%d" % (os.path.normpath(path), i))
    return out


def pairs(catalogue, band, known, std_names, by_port):
    """{(caller, callee): entry} for each High capsule and each Normal name it uses."""
    out = {}
    for e in catalogue:
        who = caller(e, band)
        if who is None:
            continue
        for n in ipc_peers.named(e, known, std_names, by_port):
            if n not in band:
                out[(who, n)] = e
    return out


def bound_problem(entry, bound):
    """Why `bound` ("file:CONST") does not bound a wait, or None."""
    path, _, const = bound.partition(":")
    if not os.path.isfile(path) or not const:
        return "%s: no such file or constant" % bound
    m = re.search(r"const\s+%s\s*:\s*u\d+\s*=\s*([\d_]+)\s*;" % re.escape(const), read(path))
    if m is None or int(m.group(1).replace("_", "")) == 0:
        return "%s: not a constant above zero" % bound
    use = re.compile(r"\b%s\b" % re.escape(const))
    for c in crates(entry) + [os.path.dirname(os.path.dirname(path))]:
        for rs in rs_files(os.path.join(c, "src")):
            for line in read(rs).splitlines():
                if use.search(line) and not re.search(r"const\s+%s\b" % re.escape(const), line) \
                        and not line.lstrip().startswith("//"):
                    return None
    return "%s: defined but bounds no call" % bound


def judge(found, table, band):
    """The lines that fail: pairs with no row, rows with no pair, rows
    with no reason or no live bound, and never_high names in the band."""
    bad, rows = [], {}
    for r in table.get("pair", []):
        key = (r.get("caller"), r.get("callee"))
        if key in rows:
            bad.append("%s -> %s: two rows" % key)
        rows[key] = r
        if key not in found:
            bad.append("%s -> %s: a row for a pair the code no longer has" % key)
            continue
        if r.get("verdict") not in VERDICTS or not r.get("why", "").strip():
            bad.append("%s -> %s: a verdict of %s and a why are needed" % (key + (" or ".join(VERDICTS),)))
            continue
        if r["verdict"] == "bounded":
            if not r.get("bounds"):
                bad.append("%s -> %s: bounded, but no bound named" % key)
            for b in r.get("bounds", []):
                why = bound_problem(found[key], b)
                if why:
                    bad.append("%s -> %s: %s" % (key + (why,)))
    for key in sorted(set(found) - set(rows)):
        bad.append("%s -> %s: a High program names a Normal one with no row in %s; "
                   "raise the callee, bound the call, or say why it never waits" % (key + (TABLE,)))
    for pattern in table.get("never_high", {}).get("names", []):
        for n in sorted(band):
            if ipc_peers.covers(pattern, n):
                bad.append("%s is High, and %s says it may never be: it computes long" % (n, TABLE))
    return bad


def main(argv):
    band = high()
    known = ipc_peers.names()
    std_names = ipc_peers.literals(ipc_peers.STD_DIR) & known
    catalogue = json.loads(read(ipc_peers.CATALOGUE))
    found = pairs(catalogue, band, known, std_names, ipc_peers.ports(catalogue))
    table = tomllib.loads(read(TABLE))
    if "--list" in argv:
        rows = {(r["caller"], r["callee"]): r for r in table.get("pair", [])}
        for key in sorted(found):
            r = rows.get(key, {})
            print("%s -> %s: %s" % (key + (r.get("verdict", "NO ROW"),)))
            for p in places(found[key], key[1]):
                print("    " + p)
    bad = judge(found, table, band)
    if bad:
        print("\n".join(bad), file=sys.stderr)
        return 1
    print("ok %d High -> Normal pairs, each bounded or never waiting (%s)" % (len(found), TABLE))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

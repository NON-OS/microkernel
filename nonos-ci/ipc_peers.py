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
"""Each capsule IPC peer list, and the check that holds its code to it.

A capsule manifest names the services it may send to (CAPSULE_IPC_PEERS in
its Capsule.mk, signed as ipc_peers; INT-2026-001), and the kernel refuses a
send outside it. The list is derived from the code: every registered service
name (src/services/registry/system_names.txt) that a string literal of the
capsule crate, or of what it uses of a crate it reaches by path dependency,
hands to a lookup or a call (ipc_peers_reach.py), and
the platform layer of the names nonos-std uses for a capsule built with std, and
the service of every port its code fixes as a constant named `*PORT*`, for a
capsule that calls a service by port rather than by name (power calls acpi on
4530 before every soft-off; left off its list, the call is refused, power goes
on without its answer, and the values a \\_PTS or \\_S5 method would give the
soft-off are lost). A root with more than WILD_AT names, or any root once a
list would pass MAX_PEERS, is written as `root.*` (which the kernel matches as
the root and every name below it), except the network services and the drivers
(NAMED_ROOTS), which are always named one by one.

    python3 nonos-ci/ipc_peers.py --check   every Capsule.mk list covers its code
    python3 nonos-ci/ipc_peers.py --write   rewrite the lists from the code
"""
import json
import os
import re
import sys
import tomllib

from ipc_peers_net import reachable
from ipc_peers_reach import Crates, rs_files

NAMES_FILE = "src/services/registry/system_names.txt"
DISPLAYS_FILE = "src/services/registry/displays.rs"
# A served box is reached at the wire's prefix and the capsule's name, for
# each capsule the kernel's table pairs with a listing. No registered name
# holds it, so a window that calls its box is held to it here too: SimpleX
# looked up linux.serve.app.simplex unlisted and every lookup was refused.
SERVES_FILE = "src/services/registry/serves.rs"
WIRE_OPS_FILE = "userland/nonos_serve_wire/src/ops.rs"
WIRE_PREFIX = re.compile(rb'ENDPOINT_PREFIX\s*:\s*&str\s*=\s*"([^"]+)"')
SERVES_TABLE = re.compile(rb'SERVES\s*:[^=]*=\s*&\[(.*?)\];', re.S)
SERVES_ROW = re.compile(rb'\(\s*"([a-z][a-z0-9_.-]*)"\s*,\s*[A-Z_][A-Z0-9_]*\s*\)')
# Sends to a pid learnt at run time, which no literal names: the window manager
# notifies the owner of every window, whatever app (notify_fanout, keys_notify, popup_done).
BY_PID = {"capsule_wm": {"app.*"}}
CATALOGUE = "tools/nix/capsules.json"
STD_DIR = "toolchain/nonos-std"
MAX_PEERS = 64
WILD_AT = 2
# Names in a capsule's code that are never a send of it, so never listed; a
# send to one is refused. The attack capsule proves the peer list refuses a
# service its capabilities would admit (wm). The stage reaper reads the names
# of the processes it waits for with MkProcStat (spawn_proof), and links
# libc's admin::restart without calling it (power). The Linux box builds
# capsule_linux's tree box-only: it shows no window, reaches no network and
# no person's files, and restarts nothing, so the window, app, network,
# TLS and power names its crates hold are never a send of it; its one peer
# is the store.
BOX_OFF = {
    "app.audio_player", "app.browser", "app.calculator", "app.file_manager",
    "app.image_viewer", "app.nonos_wallet", "app.simplex", "app.store", "app.text_editor",
    "app.video_player", "clipboard", "compositor", "crypto_pool", "desktop_shell",
    "input_router", "policy", "power", "wm",
}
OFF_LIST = {"capsule_attack": {"wm"}, "capsule_stage_reaper": {"spawn_proof", "power"},
            "capsule_linux_box": BOX_OFF}
PORT_CONST = re.compile(rb'const\s+\w*PORT\w*\s*:\s*u\d+\s*=\s*(\d[\d_]*)\s*;')
# Never written as root.*: each network service, driver and served box a
# capsule may reach is named.
NAMED_ROOTS = {"net", "driver", "linux"}
LITERAL = re.compile(rb'"([a-z][a-z0-9_.-]*)"')
MOUNT = re.compile(rb'#\[path\s*=\s*"([^"]+\.rs)"\]')
LINE = re.compile(r"^CAPSULE_IPC_PEERS\s*:=(.*)$", re.M)
# A comment names no peer: a line that starts as one, and a block one that
# starts a line. A send names its service in code.
COMMENT = re.compile(rb"^[ \t]*//[^\n]*$|^[ \t]*/\*.*?\*/", re.M | re.S)


def names():
    """The registered names, and the display drivers the compositor and
    About look up by name, whether or not a capsule serves one yet."""
    with open(NAMES_FILE, encoding="utf-8") as f:
        out = {l.strip() for l in f if l.strip()}
    with open(DISPLAYS_FILE, "rb") as f:
        out |= {m.decode() for m in LITERAL.findall(f.read())}
    return out | served()


def served():
    """Each name a box is served at: the wire's prefix and each capsule of
    the kernel's table."""
    with open(WIRE_OPS_FILE, "rb") as f:
        prefix = WIRE_PREFIX.search(f.read()).group(1).decode()
    with open(SERVES_FILE, "rb") as f:
        table = SERVES_TABLE.search(COMMENT.sub(b"", f.read())).group(1)
    return {prefix + m.decode() for m in SERVES_ROW.findall(table)}


def literals(root):
    """Every lowercase string literal in the .rs files under `root`, tests
    left out, and in every file one of them mounts by `#[path = "..."]`.
    The compositor mounts the kernel display table that way
    (src/services/registry/displays.rs); its names were missed, its list
    left out driver.virtio_gpu0, the lookup was refused, and every image
    went black after the splash."""
    out, seen = set(), set()
    for d, _, files in os.walk(root):
        for f in files:
            if f.endswith(".rs") and "test" not in f:
                out |= file_literals(os.path.join(d, f), seen)
    return out


def file_literals(path, seen):
    """The literals of one file and of each file it mounts by path."""
    path = os.path.normpath(path)
    if path in seen or not os.path.isfile(path):
        return set()
    seen.add(path)
    with open(path, "rb") as fh:
        text = fh.read()
    out = {m.decode() for m in LITERAL.findall(COMMENT.sub(b"", text))}
    for m in MOUNT.findall(text):
        out |= file_literals(os.path.join(os.path.dirname(path), m.decode()), seen)
    return out


def ports(catalogue):
    """Each service port the catalogue fixes, and the name served on it."""
    out = {}
    for e in catalogue:
        for ep in [e["service_endpoint"]] + e["instance_endpoints"].split():
            if ep.startswith("service:"):
                _, port, name = ep.split(":", 2)
                out[int(port)] = name
    return out


def ported(root, by_port):
    """The services `root` reaches by a `*PORT*` constant, tests left out."""
    out = set()
    for d, _, files in os.walk(root):
        for f in files:
            if f.endswith(".rs") and "test" not in f:
                with open(os.path.join(d, f), "rb") as fh:
                    for m in PORT_CONST.findall(fh.read()):
                        port = int(m.decode().replace("_", ""))
                        if port in by_port:
                            out.add(by_port[port])
    return out


def path_deps(crate, seen):
    """`crate` and every crate it reaches by a path dependency."""
    crate = os.path.normpath(crate)
    if crate in seen or not os.path.isfile(os.path.join(crate, "Cargo.toml")):
        return
    seen.add(crate)
    with open(os.path.join(crate, "Cargo.toml"), "rb") as f:
        toml = tomllib.load(f)
    tables = [toml.get("dependencies", {})]
    tables += [t.get("dependencies", {}) for t in toml.get("target", {}).values()]
    for table in tables:
        for dep in table.values():
            if isinstance(dep, dict) and "path" in dep:
                path_deps(os.path.join(crate, dep["path"]), seen)


def own(entry):
    """The names a capsule serves, which it never needs to list."""
    eps = [entry["service_endpoint"], entry["reply_endpoint"]] + entry["instance_endpoints"].split()
    return {e.rsplit(":", 1)[-1] for e in eps if e}


def named(entry, known, std_names, by_port=None):
    """The registered names the code uses of a capsule, its own left out."""
    if entry["target"] != "x86_64-nonos-user":
        return set()
    found = set()
    if not entry["prebuilt"]:
        crates, own_dir = set(), os.path.normpath(entry["dir"])
        path_deps(entry["dir"], crates)
        reach = Crates(LITERAL, COMMENT, MOUNT)
        for c in sorted(crates):
            for path in rs_files(os.path.join(c, "src")):
                reach.add(path, c == own_dir)
            found |= ported(os.path.join(c, "src"), by_port or {})
        found |= reach.counted() & known
    # Only a capsule that links std reaches the platform layer of nonos-std; one
    # built on core and alloc alone names only what its own crates name.
    if "std" in entry["build_std"].split(",") or entry["prebuilt"]:
        found |= std_names
    base = os.path.basename(os.path.normpath(entry["dir"]))
    found |= BY_PID.get(base, set())
    return reachable(entry, found) - own(entry) - OFF_LIST.get(base, set())


def collapse(found):
    """The list for `found`: names, a root of many as `root.*`."""
    roots = {}
    for n in found:
        roots.setdefault(n.split(".")[0], set()).add(n)

    def build(limit):
        out = set()
        for root, members in roots.items():
            dotted = [m for m in members if "." in m]
            if len(members) > limit and dotted and root not in NAMED_ROOTS:
                out.add(root + ".*")
                out |= {m for m in members if "." not in m}
            else:
                out |= members
        return sorted(out)

    out = build(WILD_AT)
    return out if len(out) <= MAX_PEERS else build(1)


def covers(entry, name):
    """The rule of the kernel (security/nonos_id_cert/schema/glob_match.rs)."""
    if entry.endswith(".*"):
        prefix = entry[:-2]
        return name == prefix or name.startswith(prefix + ".")
    return entry == name


def capsule_mk(entry):
    return os.path.join(entry["dir"], "Capsule.mk")


def declared(path):
    with open(path, encoding="utf-8") as f:
        m = LINE.search(f.read())
    return None if m is None else m.group(1).split()


def write(path, peers):
    with open(path, encoding="utf-8") as f:
        text = f.read()
    line = "CAPSULE_IPC_PEERS        := " + " ".join(peers)
    if LINE.search(text):
        text = LINE.sub(line.rstrip(), text, count=1)
    else:
        text = re.sub(r"^(include nonos-mk/capsule\.mk)$", line.rstrip() + r"\n\1", text,
                      count=1, flags=re.M)
    with open(path, "w", encoding="utf-8") as f:
        f.write(text)


def main():
    mode = sys.argv[1] if len(sys.argv) > 1 else "--check"
    known = names()
    std_names = literals(STD_DIR) & known
    with open(CATALOGUE, encoding="utf-8") as f:
        catalogue = json.load(f)
    by_port = ports(catalogue)
    bad = []
    for entry in catalogue:
        path = capsule_mk(entry)
        if not os.path.isfile(path):
            continue
        found = named(entry, known, std_names, by_port)
        if mode == "--write":
            write(path, collapse(found))
            continue
        peers = declared(path)
        if peers is None:
            bad.append("%s: no CAPSULE_IPC_PEERS" % path)
            continue
        if len(peers) > MAX_PEERS:
            bad.append("%s: %d peers, more than %d" % (path, len(peers), MAX_PEERS))
        for n in sorted(found):
            if not any(covers(p, n) for p in peers):
                bad.append("%s: the code names %s, which CAPSULE_IPC_PEERS does not cover" % (path, n))
    if bad:
        print("\n".join(bad), file=sys.stderr)
        return 1
    if mode == "--check":
        print("ok every capsule's IPC peer list covers the services its code names")
    return 0


if __name__ == "__main__":
    sys.exit(main())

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
"""Which std packages go-std runs. A package is chosen when it has tests
for nonos/amd64 and they need neither the network nor a process of their
own: a package of the network trees, or whose tests dial, listen, look a
name up or start an httptest server, needs the network; one whose tests
start a process themselves (os/exec, StartProcess, ForkExec) needs
process spawn. The testenv helpers that run the go tool or the test binary
again skip on both sides: go-std is one program, and its build answers
that it starts no process (userland/nonos_go/std/testenv). Packages left out by hand, with the measured reason, come
from userland/nonos_go/std/left_out.txt."""

import json
import os
import re

NET_TREES = ("net/http", "net/rpc", "net/smtp", "crypto/tls", "log/syslog", "internal/nettest")
NET = re.compile(r"\bnet\.(?:Dial(?:Timeout|TCP|UDP|IP|Unix)?|Listen(?:TCP|UDP|IP|Unix|Unixgram|Packet|MulticastUDP)?"
                 r"|Lookup[A-Z]\w*|Resolve\w*Addr)\(|\bhttptest\.|\btls\.(?:Dial|Listen)\w*\("
                 r"|\btestenv\.MustHaveExternalNetwork\b|\bnettest\.")
SPAWN = re.compile(r'"os/exec"|\bos\.StartProcess\b|\bsyscall\.(?:ForkExec|StartProcess|Exec)\b')


def listing(text):
    """The objects of go list -json, one after another."""
    dec, out, i = json.JSONDecoder(), [], 0
    while True:
        while i < len(text) and text[i].isspace():
            i += 1
        if i == len(text):
            return out
        obj, i = dec.raw_decode(text, i)
        out.append(obj)


def in_tree(path, trees):
    return any(path == t or path.startswith(t + "/") for t in trees)


def reason(pkg, source):
    """Why pkg is left out, or None. source is the text of its test files."""
    if pkg["ImportPath"] == "net" or in_tree(pkg["ImportPath"], NET_TREES) or NET.search(source):
        return "needs the network"
    if pkg["ImportPath"] == "os/exec" or SPAWN.search(source):
        return "starts a process: go-std is one program and holds no process spawn"
    return None


def read_sources(pkg):
    text = []
    for name in pkg.get("TestGoFiles", []) + pkg.get("XTestGoFiles", []):
        with open(os.path.join(pkg["Dir"], name), encoding="utf-8", errors="replace") as f:
            text.append(f.read())
    return "\n".join(text)


def by_hand(text):
    """left_out.txt: PATH REASON a line; # starts a comment."""
    out = {}
    for line in text.splitlines():
        line = line.strip()
        if line and not line.startswith("#"):
            path, _, why = line.partition(" ")
            out[path] = why.strip()
    return out


def choose(pkgs, hand, read=read_sources):
    """(chosen paths, [(path, why)]), each in import path order, among the
    packages that have tests."""
    chosen, left = [], []
    for pkg in sorted(pkgs, key=lambda p: p["ImportPath"]):
        if not (pkg.get("TestGoFiles") or pkg.get("XTestGoFiles")):
            continue
        path = pkg["ImportPath"]
        why = hand.get(path) or reason(pkg, read(pkg))
        if why:
            left.append((path, why))
        else:
            chosen.append(path)
    return chosen, left

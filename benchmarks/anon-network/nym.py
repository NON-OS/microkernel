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
"""The Nym side of CMP-NET: the exit a run uses, and the client set up
fresh for it. The client needs the address of a network requester, the
exit that opens the connection; a fixed address in the repo would go stale
when its node leaves, so each run reads Nym's own directory, keeps the
nodes that declare an exit network requester, and picks one with a seeded
random choice. The seed and the address picked are recorded beside the
result, so a run can be repeated and no one exit decides the row."""

import json
import os
import random
import subprocess
import time
import urllib.request

DIRECTORY = "https://validator.nymtech.net/api/v1/nym-nodes/described?size=1000"


def exits(nodes):
    """The network requester addresses of `nodes`, in node id order."""
    out = []
    for node in sorted(nodes, key=lambda n: n.get("node_id", 0)):
        d = node.get("description") or {}
        nr = d.get("network_requester") or {}
        if (d.get("declared_role") or {}).get("exit_nr") and nr.get("address"):
            out.append(nr["address"])
    return out


def directory(url=DIRECTORY, timeout=60):
    """The exits the directory lists now; none raises, so a run never
    picks from an empty list."""
    with urllib.request.urlopen(url, timeout=timeout) as r:
        found = exits(json.load(r)["data"])
    if not found:
        raise RuntimeError(f"{url} lists no node with a network requester")
    return found


def pick(found, seed, rep):
    """The exit for repetition `rep`: the same seed picks the same exits."""
    return random.Random(f"{seed}-{rep}").choice(found)


def init(binary, home, provider, log_path, timeout):
    """Sets up a client of its own under `home` against `provider`, its
    output to `log_path`; the seconds it took, which count into the
    bootstrap, since a fresh client picks and registers with its gateway
    here. A nonzero exit raises, with the last line it printed."""
    t0 = time.perf_counter()
    r = subprocess.run([binary, "init", "--id", "bench", "--provider", provider], capture_output=True,
                       text=True, timeout=timeout, env=dict(os.environ, HOME=home))
    with open(log_path, "w") as log:
        log.write(r.stdout + r.stderr)
    if r.returncode != 0:
        tail = (r.stdout + r.stderr).strip().splitlines()[-1:] or ["no output"]
        raise RuntimeError(f"nym init exited {r.returncode}: {tail[0]}")
    return time.perf_counter() - t0


def fresh(pins, work, provider, log_path, timeout, note):
    """A fresh client in `work` against `provider`, both noted; the seconds
    its init took, or None, noted as a failed bootstrap, when it failed."""
    note(f"NET nym provider={provider}")
    try:
        return init(os.path.join(pins, "nym-socks5-client"), work, provider, log_path + ".init", timeout)
    except (RuntimeError, subprocess.TimeoutExpired) as e:
        note(f"NET nym bootstrap FAIL {e}")
        return None

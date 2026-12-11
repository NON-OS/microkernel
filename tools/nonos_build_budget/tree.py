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
"""What a build holds while it runs: the resident memory of its process
tree, and the bytes used on the filesystems it writes to.

The tree is every process below a given one, by parent, and every process
of a nix build user (nixbld*): under a nix daemon the builders are the
the children of the daemon, not those of the command, and their memory is that of the build."""

import os
import pwd


def build_uids():
    return {u.pw_uid for u in pwd.getpwall() if u.pw_name.startswith("nixbld")}


def _stat(pid):
    with open(f"/proc/{pid}/stat") as f:
        rest = f.read().rsplit(")", 1)[1].split()
    with open(f"/proc/{pid}/statm") as f:
        pages = int(f.read().split()[1])
    return int(rest[1]), os.stat(f"/proc/{pid}").st_uid, pages


def tree_rss(root, uids=None, page=os.sysconf("SC_PAGE_SIZE")):
    """Bytes resident below `root` (itself included) and in build users'
    processes."""
    uids = build_uids() if uids is None else uids
    procs = {}
    for pid in os.listdir("/proc"):
        if pid.isdigit():
            try:
                procs[int(pid)] = _stat(pid)
            except (OSError, IndexError, ValueError):
                continue
    kids = {}
    for pid, (ppid, _, _) in procs.items():
        kids.setdefault(ppid, []).append(pid)
    seen, todo = set(), [root]
    while todo:
        pid = todo.pop()
        if pid in procs and pid not in seen:
            seen.add(pid)
            todo.extend(kids.get(pid, []))
    seen |= {pid for pid, (_, uid, _) in procs.items() if uid in uids}
    return sum(procs[pid][2] for pid in seen) * page


def used(paths):
    """Bytes used on each distinct filesystem holding one of `paths`."""
    total, devs = 0, set()
    for p in paths:
        while p and not os.path.exists(p):
            p = os.path.dirname(p)
        if not p or os.stat(p).st_dev in devs:
            continue
        devs.add(os.stat(p).st_dev)
        s = os.statvfs(p)
        total += (s.f_blocks - s.f_bfree) * s.f_frsize
    return total

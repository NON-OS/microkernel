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
"""PV3: nothing identifying in what leaves (host name, MAC, time zone, locale, machine ID).

Scans published files and directories, and with --git a repository
identities, commit dates and messages. Exit 0 pass, 1 fail, 2 input unreadable."""

import argparse
import os
import re
import socket
import sys
from collections import Counter
from pathlib import Path

from .identifying_git import Unreadable, scan_git
from .identifying_patterns import MAC, Patterns

TAG = "[pv3]"
BINARY_LIMIT = 8 << 20
IDENTITY = re.compile(r"^\s*(.*?)\s*<([^<>\s]+)>\s*$")


def walk_error(e):
    raise Unreadable(f"{e.filename}: {e.strerror or e}")


def identity(text):
    m = IDENTITY.match(text)
    if not m or not m.group(1):
        raise argparse.ArgumentTypeError(f"expected NAME<EMAIL>, got {text!r}")
    return m.group(1), m.group(2).lower()


def mac(text):
    if not MAC.fullmatch(text):
        raise argparse.ArgumentTypeError(f"expected a MAC like 52:54:00:12:34:56, got {text!r}")
    return text.lower().replace("-", ":")


def add(subparsers):
    p = subparsers.add_parser("pv3", help=__doc__.split("\n", 1)[0], description=__doc__)
    p.add_argument("paths", nargs="*", help="published files or directories (walked, .git skipped)")
    p.add_argument("--git", metavar="REPO", help="also scan this repository's commits")
    p.add_argument("--allow-identity", action="append", type=identity, default=[], metavar="NAME<EMAIL>")
    p.add_argument("--allow-mac", action="append", type=mac, default=[], help="e.g. the QEMU NIC 52:54:00:12:34:56")
    p.add_argument("--allow-path", action="append", default=[], help="a home path prefix to allow, e.g. /home/user/")
    p.add_argument("--hostname", action="append", default=[], help="a host name to look for (repeatable)")
    p.add_argument("--no-local-hostname", action="store_true", help="do not add this machine's host name")
    p.set_defaults(func=run)
    return p


def files(paths):
    for root in paths:
        root = Path(root)
        if not root.exists():
            raise Unreadable(f"{root}: no such file or directory")
        if root.is_file():
            yield root
            continue
        for d, dirs, names in os.walk(root, onerror=walk_error):
            dirs[:] = sorted(x for x in dirs if x != ".git")
            yield from (Path(d) / n for n in sorted(names) if not os.path.islink(Path(d) / n))


def scan_file(path, patterns):
    """Findings (where, kind, text) in one file, or None when skipped as a large binary."""
    try:
        with open(path, "rb") as f:
            if os.fstat(f.fileno()).st_size > BINARY_LIMIT and b"\0" in f.read(8192):
                return None
            f.seek(0)
            return [(f"{path}:{n}", kind, found) for n, raw in enumerate(f, 1)
                    for kind, found in patterns.line(raw.decode("latin-1"))]
    except OSError as e:
        raise Unreadable(f"{path}: {e.strerror or e}") from e


def run(args):
    if not args.paths and not args.git:
        print(f"{TAG} nothing to scan: give paths and/or --git REPO", file=sys.stderr)
        return 2
    hosts = list(args.hostname)
    if not args.no_local_hostname:
        local = socket.gethostname()
        if len(local) >= 4 and local.lower() != "localhost":
            hosts.append(local)
        else:
            print(f"{TAG} local host name {local!r} too short to search for; name it with --hostname")
    patterns = Patterns(hosts, args.allow_mac, args.allow_path)
    findings, scanned, skipped, commits = [], 0, 0, 0
    try:
        for path in files(args.paths):
            got = scan_file(path, patterns)
            if got is None:
                skipped += 1
            else:
                scanned += 1
                findings += got
        if args.git:
            got, commits = scan_git(args.git, patterns, set(args.allow_identity))
            findings += got
    except Unreadable as e:
        print(f"{TAG} cannot read input: {e}", file=sys.stderr)
        return 2
    for where, kind, found in findings:
        print(f"{TAG} {where}: {kind}: {found[:120]}")
    scope = f"{scanned} files ({skipped} binaries over 8 MiB skipped), {commits} commits"
    if findings:
        kinds = ", ".join(f"{k} {n}" for k, n in sorted(Counter(k for _, k, _ in findings).items()))
        print(f"{TAG} FAIL {len(findings)} findings ({kinds}) in {scope}")
        return 1
    print(f"{TAG} PASS 0 findings in {scope}")
    return 0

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
"""The .NET packages and store paths of tools/nix/dotnet-sources.json.

    python3 -m nonos_dotnet fetch OUT [--from DIR]
                                each package held to its size, sha256 and
                                sha512, unpacked to OUT/NAME and agreed
                                (agree.py); DIR holds the .nupkg files, else
                                they are fetched from nuget.org
    python3 -m nonos_dotnet agree OUT
                                the packages under OUT/NAME agreed again
    python3 -m nonos_dotnet store
                                each store path realised and held to its NAR
                                hash; prints NAME PATH a line
    python3 -m nonos_dotnet verify
                                each package fetched again and held; each
                                attribute evaluated over flake.lock

Fetches go to --work (default target/dotnet-src), one new directory each."""

import argparse
import os
import shutil
import sys
import subprocess
import zipfile

from . import agree, held, pins as pinlib, store

# Each error the commands raise over the packages, the store or the network.
REFUSED = (OSError, ValueError, KeyError, zipfile.BadZipFile, subprocess.CalledProcessError)


def unpacked(pins, out, work, given):
    dirs = {}
    for name, pin in sorted(pins["packages"].items()):
        nupkg = os.path.join(given, os.path.basename(pin["url"])) if given else None
        executable = (agree.ILC,) if name == agree.ILC_PACKAGE else ()
        dirs[name] = held.package(pin, os.path.join(out, name), work, nupkg, executable)
    return dirs


def verify(pins, work):
    bad = []
    for name, pin in sorted(pins["packages"].items()):
        found, path = held.fetched(pin, work)
        shutil.rmtree(os.path.dirname(path))
        print(f"{name} {'refused' if found else 'held'}")
        bad += [f"{name}: {p}" for p in found]
    return bad + store.verify(pins)


def main(argv=None):
    ap = argparse.ArgumentParser(prog="nonos_dotnet", description=__doc__.split("\n\n")[0])
    ap.add_argument("command", choices=("fetch", "agree", "store", "verify"))
    ap.add_argument("out", nargs="?", help="fetch, agree: the directory of the unpacked packages")
    ap.add_argument("--from", dest="given", help="fetch: a directory holding the .nupkg files")
    ap.add_argument("--work", default="target/dotnet-src")
    a = ap.parse_args(argv)
    if a.command in ("fetch", "agree") and not a.out:
        ap.error(f"{a.command} takes OUT")
    pins, bad = pinlib.load(), []
    try:
        if a.command == "fetch":
            bad = agree.problems(pins, unpacked(pins, a.out, a.work, a.given))
        elif a.command == "agree":
            bad = agree.problems(pins, {n: os.path.join(a.out, n) for n in pins["packages"]})
        elif a.command == "store":
            paths, bad = store.held(pins)
            for name, path in sorted(paths.items()):
                print(name, path)
        else:
            bad = verify(pins, a.work)
    except REFUSED as e:
        bad = [f"{a.command}: {e}"]
    for line in bad:
        print(f"nonos_dotnet: {line}", file=sys.stderr)
    print(f"nonos_dotnet {a.command}: {'refused' if bad else 'ok'}", file=sys.stderr)
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())

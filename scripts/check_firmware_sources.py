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
"""Every file committed under nonos-bootloader/firmware has a recorded
source and hash (tools/nix/firmware-tree.json): the linux-firmware commit and
path it is byte for byte, or what it is instead, an empty file, a short text
stand-in or a licence.

A blob in the tree with no source cannot be checked by anyone, and several
are linked into capsules. A file the record calls a text stand-in must read
as short printable text, so a real blob cannot pass as one.

    scripts/check_firmware_sources.py                  the tree against the record
    scripts/check_firmware_sources.py --upstream DIR   each upstream record against a
                                                       linux-firmware clone at DIR
    scripts/check_firmware_sources.py --self-test
"""
import hashlib
import json
import re
import subprocess
import sys

ROOT = "nonos-bootloader/firmware/"
RECORD = "tools/nix/firmware-tree.json"
TEXT_MAX = 256
KINDS = {"upstream", "empty", "text", "licence"}


def problems(record, tracked, read):
    """Each way the tracked files and the record disagree, one line each.
    tracked: paths under ROOT; read(path) returns the bytes of ROOT+path."""
    out, seen = [], {}
    for e in record.get("files", []):
        p = e.get("path")
        if p in seen:
            out.append(f"{p}: recorded twice")
        seen[p] = e
        if e.get("kind") not in KINDS:
            out.append(f"{p}: kind {e.get('kind')!r} is none of {sorted(KINDS)}")
        if e.get("kind") == "upstream" and not (re.fullmatch(r"[0-9a-f]{40}", e.get("commit", "")) and e.get("from")):
            out.append(f"{p}: an upstream record needs a 40-hex commit and a from path")
    for p in sorted(set(tracked) - set(seen)):
        out.append(f"{p}: in the tree with no recorded source")
    for p in sorted(set(seen) - set(tracked)):
        out.append(f"{p}: recorded but not in the tree")
    for p in sorted(set(seen) & set(tracked)):
        e, data = seen[p], read(p)
        if len(data) != e.get("size") or hashlib.sha256(data).hexdigest() != e.get("sha256"):
            out.append(f"{p}: size or sha256 is not the recorded one")
        elif e.get("kind") == "empty" and data:
            out.append(f"{p}: recorded empty, holds {len(data)} bytes")
        elif e.get("kind") == "text" and not (0 < len(data) <= TEXT_MAX and all(32 <= b < 127 or b in (9, 10, 13) for b in data)):
            out.append(f"{p}: recorded as a text stand-in, but is not short printable text")
    return out


def upstream(record, repo):
    """Each upstream record whose bytes the clone at that commit does not hold."""
    out = []
    for e in record["files"]:
        if e.get("kind") != "upstream":
            continue
        r = subprocess.run(["git", "-C", repo, "cat-file", "blob", f"{e['commit']}:{e['from']}"], capture_output=True)
        if r.returncode != 0 or hashlib.sha256(r.stdout).hexdigest() != e["sha256"]:
            out.append(f"{e['path']}: not {e['from']} at {e['commit'][:12]}")
    return out


def self_test():
    blob, text = b"\x7fELF\x00\x01", b"Vendor X firmware v1"
    files = {"a/fw.bin": blob, "a/stub.bin": text, "a/none.bin": b""}

    def rec(**over):
        r = [{"path": "a/fw.bin", "kind": "upstream", "commit": "a" * 40, "from": "x/fw.bin"},
             {"path": "a/stub.bin", "kind": "text"}, {"path": "a/none.bin", "kind": "empty"}]
        for e in r:
            e.update(size=len(files[e["path"]]), sha256=hashlib.sha256(files[e["path"]]).hexdigest())
            e.update(over.get(e["path"], {}))
        return {"files": r}

    def check(r, tracked=tuple(files)):
        return problems(r, list(tracked), files.__getitem__)

    assert check(rec()) == []
    assert check(rec(), tuple(files)[:2]) == ["a/none.bin: recorded but not in the tree"]
    changed = rec(**{"a/fw.bin": {"sha256": "0" * 64}})
    assert check(changed) == ["a/fw.bin: size or sha256 is not the recorded one"]
    hidden = rec(**{"a/fw.bin": {"kind": "text"}})
    assert check(hidden) == ["a/fw.bin: recorded as a text stand-in, but is not short printable text"]
    loose = rec(**{"a/fw.bin": {"commit": "main"}})
    assert check(loose) == ["a/fw.bin: an upstream record needs a 40-hex commit and a from path"]
    extra = dict(files, **{"a/new.bin": b"x"})
    assert problems(rec(), list(extra), extra.__getitem__) == ["a/new.bin: in the tree with no recorded source"]
    print("firmware-sources: self-test ok")


def main(argv):
    if argv[1:] == ["--self-test"]:
        self_test()
        return 0
    with open(RECORD, encoding="utf-8") as f:
        record = json.load(f)
    if argv[1:2] == ["--upstream"] and len(argv) == 3:
        bad = upstream(record, argv[2])
    else:
        tracked = [p[len(ROOT):] for p in subprocess.run(
            ["git", "ls-files", ROOT], capture_output=True, text=True, check=True).stdout.split()]

        def read(p):
            with open(ROOT + p, "rb") as f:
                return f.read()

        bad = problems(record, tracked, read)
    for line in bad:
        print(f"firmware-sources: {line}")
    if bad:
        return 1
    if argv[1:2] == ["--upstream"]:
        print(f"ok every upstream record is byte for byte its file in {argv[2]}")
    else:
        print(f"ok every file under {ROOT} has its recorded source and hash ({len(record['files'])} files)")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))

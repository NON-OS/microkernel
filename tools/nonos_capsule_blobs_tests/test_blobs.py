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

"""tools/nonos-capsule-blobs on a capsule of the catalogue: `make` writes one
object per piece with its section and symbols, `--drop` leaves one out, and
`check` reads every piece back out of a linked image by its symbols, failing
on a piece whose bytes are not its file and on pieces that overlap."""

import hashlib
import importlib.machinery
import importlib.util
import json
import os
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

HERE = os.path.dirname(os.path.abspath(__file__))
TOOL = os.path.join(os.path.dirname(HERE), "nonos-capsule-blobs")
LD = shutil.which("ld.lld") or shutil.which("ld")


def load():
    loader = importlib.machinery.SourceFileLoader("nonos_capsule_blobs", TOOL)
    spec = importlib.util.spec_from_loader("nonos_capsule_blobs", loader)
    mod = importlib.util.module_from_spec(spec)
    loader.exec_module(mod)
    return mod


SCRIPT = """PHDRS { ro PT_LOAD FLAGS(4); rw PT_LOAD FLAGS(6); }
SECTIONS { . = 0x400000; .rodata : { PROVIDE(__nonos_capsules_start = .);
*(SORT_BY_NAME(.nonos.capsule.*)) PROVIDE(__nonos_capsules_end = .); } :ro
.data ALIGN(0x1000) : { *(.data) } :rw }"""


class Blobs(unittest.TestCase):
    def setUp(self):
        self.mod = load()
        self.tmp = Path(tempfile.mkdtemp())
        self.root = self.tmp / "tree"
        files = {"elf": b"\x7fELF one", "cert": b"cert", "manifest": b"manifest!", "trailer": b"zk"}
        for name, data in files.items():
            (self.root / "c").mkdir(parents=True, exist_ok=True)
            (self.root / "c" / name).write_bytes(data)
        (self.root / "nonos-data/trust/policy").mkdir(parents=True)
        (self.root / "nonos-data/trust/policy/zk_capsule_policy_root.bin").write_bytes(bytes(range(32)))
        (self.root / "tools/nix").mkdir(parents=True)
        entry = {"slug": "one", "prebuilt": "c/elf", "dir": "", "target": "", "bin": "",
                 "cert": "c/one.nonos_id_cert.bin", "manifest": "c/manifest", "trailer": "c/trailer"}
        os.rename(self.root / "c/cert", self.root / entry["cert"])
        (self.root / "tools/nix/capsules.json").write_text(json.dumps([entry]))
        self.mod.ROOT = self.root

    def link(self, out):
        """A kernel stand-in that references every piece, linked from the objects."""
        refs = self.tmp / "refs.s"
        names = [f"__nonos_capsule_{p['stem']}_{p['piece']}_{e}"
                 for p in json.loads((out / "pieces.json").read_text()) for e in ("start", "end")]
        names += ["__nonos_capsules_start", "__nonos_capsules_end"]
        refs.write_text(".data\n" + "".join(f".quad {n}\n" for n in names))
        subprocess.run(["as", "-o", str(self.tmp / "refs.o"), str(refs)], check=True)
        (self.tmp / "k.ld").write_text(SCRIPT)
        image = self.tmp / "kernel"
        objs = sorted(str(o) for o in out.glob("*.o"))
        subprocess.run([LD, "-T", str(self.tmp / "k.ld"), "-o", str(image), str(self.tmp / "refs.o"), *objs],
                       check=True)
        return image

    def test_every_piece_is_an_object_and_reads_back(self):
        out = self.tmp / "blobs"
        listed = self.mod.make(out, ["one"])
        self.assertEqual([(p["stem"], p["piece"]) for p in listed],
                         [("one", "elf"), ("one", "nonos_id_cert"), ("one", "manifest"),
                          ("one", "zk_trailer"), ("policy", "zk_capsule_policy_root")])
        self.assertEqual(listed[2]["sha256"], hashlib.sha256(b"manifest!").hexdigest())
        self.mod.check(self.link(out), out)

    def test_a_piece_whose_file_changed_fails_the_check_by_name(self):
        out = self.tmp / "blobs"
        self.mod.make(out, ["one"])
        image = self.link(out)
        (self.root / "c/manifest").write_bytes(b"manifest?")
        with self.assertRaises(SystemExit):
            self.mod.check(image, out)

    def test_an_empty_piece_or_a_short_root_is_refused(self):
        (self.root / "c/trailer").write_bytes(b"")
        with self.assertRaises(SystemExit):
            self.mod.make(self.tmp / "blobs", ["one"])
        (self.root / "c/trailer").write_bytes(b"zk")
        (self.root / "nonos-data/trust/policy/zk_capsule_policy_root.bin").write_bytes(bytes(31))
        with self.assertRaises(SystemExit):
            self.mod.make(self.tmp / "blobs2", ["one"])

    def test_a_piece_in_a_writable_segment_fails_the_check(self):
        out = self.tmp / "blobs"
        self.mod.make(out, ["one"])
        global SCRIPT
        kept, SCRIPT = SCRIPT, SCRIPT.replace("FLAGS(4)", "FLAGS(6)")
        try:
            image = self.link(out)
        finally:
            SCRIPT = kept
        with self.assertRaises(SystemExit):
            self.mod.check(image, out)

    def test_drop_leaves_the_one_piece_out(self):
        out = self.tmp / "blobs"
        listed = self.mod.make(out, ["one"], drop="one.manifest")
        self.assertNotIn("manifest", [p["piece"] for p in listed])
        self.assertFalse((out / "one.manifest.o").exists())


if __name__ == "__main__":
    unittest.main()

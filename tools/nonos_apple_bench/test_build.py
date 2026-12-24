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
"""The order of the build and where its keys lie, with every command
recorded and none run."""

import tempfile
import types
import unittest
from pathlib import Path

from . import build, keys
from .test_patch import READ, WRITE, elf_of, words

PUBLIC = "ab" * 32
TOOLS = types.SimpleNamespace(**{n: n for n in ("enroll", "sign", "embed", "object", "capsule_sign", "objcopy")})


class Recorder:
    """A shell that writes what each tool would, and what it was given."""

    def __init__(self, tree):
        self.tree, self.calls = tree, []
        for path in (tree / build.KERNEL, tree / build.STAGE / "target/bench" / build.STAGE_TARGET):
            path.parent.mkdir(parents=True)
            path.write_bytes(elf_of(words(READ, WRITE)))

    def __call__(self, argv, env=None, cwd="."):
        argv = [str(a) for a in argv]
        given = [Path(a).read_bytes() for a in argv if Path(a).is_absolute() and Path(a).is_file()]
        self.calls.append(types.SimpleNamespace(argv=argv, env=env or {}, given=given))
        if argv[0] == "objcopy":
            Path(argv[-1]).write_bytes(words(READ, WRITE))
        if argv[:2] == ["openssl", "ec"]:
            Path(argv[-1]).write_bytes(b"der\x04" + bytes(range(64)))
        return f"Public Key (hex): {PUBLIC}\n" if argv[0] == "sign" else ""

    def one(self, *start):
        found = [i for i, c in enumerate(self.calls) if c.argv[:len(start)] == list(start)]
        assert len(found) == 1, (start, found)
        return found[0]


class Build(unittest.TestCase):
    def setUp(self):
        box = tempfile.TemporaryDirectory()
        self.addCleanup(box.cleanup)
        self.box = Path(box.name).resolve()
        self.work = self.box / "work"
        self.work.mkdir()
        self.sh = Recorder(self.box / "tree")
        self.keys = keys.Keys(self.box / "keys")
        self.keys.make(self.sh, "capsule_sign")
        self.out, self.counts = build.boot_object(self.sh, TOOLS, self.keys, self.work)

    def test_what_is_enrolled_is_already_patched(self):
        self.assertEqual(self.counts, (2, 2))
        plain, patched = elf_of(words(READ, WRITE)), (self.work / "stage.elf").read_bytes()
        self.assertNotEqual(plain, patched)
        raw = (self.work / "stage.bin").read_bytes()
        self.assertEqual(self.sh.calls[self.sh.one("enroll", "apple-stage1")].given, [patched, raw])
        self.assertEqual(self.sh.calls[self.sh.one("enroll", "kernel")].given, [patched])
        signed = self.sh.calls[self.sh.one("sign")]
        self.assertIn(patched, signed.given)
        carried = self.sh.calls[self.sh.one("object")]
        self.assertIn(raw, carried.given)
        self.assertIn(patched, carried.given)

    def test_the_object_carries_the_evidence_made_for_the_patched_stage(self):
        argv = self.sh.calls[self.sh.one("object")].argv
        for flag, name in (("--stage-trailer", "stage-trailer.bin"), ("--boot-record", "record.bin")):
            self.assertEqual(argv[argv.index(flag) + 1], str(self.work / name))
        self.assertNotIn("--no-evidence", argv)
        self.assertLess(self.sh.one("enroll", "apple-stage1"), self.sh.one("python3", "tools/nonos-policy-approve"))

    def test_the_kernel_logs_to_the_panel_and_trusts_the_policy_key_of_the_run(self):
        env = self.sh.calls[self.sh.one("make", "nonos-mk-arm")].env
        self.assertEqual(env, {"NONOS_FBCONSOLE": "1", "NONOS_DEVICE_POLICY_PUBKEY": str(self.keys.policy_pub)})
        build.kernel(self.sh, TOOLS, self.keys, self.work, desktop=True)
        self.assertNotIn("NONOS_FBCONSOLE", self.sh.calls[self.sh.one("make", "nonos-mk-arm-gui")].env)
        self.assertEqual(self.keys.policy_pub.read_bytes(), bytes(range(64)))
        self.assertEqual(self.keys.ed25519_pub.read_bytes(), bytes.fromhex(PUBLIC))


class Failing(unittest.TestCase):
    def test_a_command_that_fails_ends_the_run_and_shows_why(self):
        with tempfile.TemporaryDirectory() as d:
            sh = build.Shell(Path(d), Path(d) / "log")
            self.assertEqual(sh(["sh", "-c", "echo $WHO"], {"WHO": "stage"}), "stage\n")
            with self.assertRaisesRegex(SystemExit, "sh ended with 3\nno room"):
                sh(["sh", "-c", "echo no room; exit 3"])
            self.assertIn("no room", (Path(d) / "log").read_text())


class Where(unittest.TestCase):
    def test_a_folder_in_the_repository_is_refused(self):
        with tempfile.TemporaryDirectory() as d:
            tree = Path(d).resolve() / "tree"
            (tree / "target").mkdir(parents=True)
            (Path(d) / "link").symlink_to(tree)
            for inside in (tree, tree / "target", tree / "target/new", Path(d) / "link/target"):
                with self.subTest(inside=inside), self.assertRaisesRegex(ValueError, "in the repository"):
                    keys.outside(inside, tree)
            self.assertEqual(keys.outside(Path(d) / "tree-out", tree), tree.parent / "tree-out")

    def test_the_keys_are_private_to_the_person_and_deleted(self):
        with tempfile.TemporaryDirectory() as d:
            sh = Recorder(Path(d) / "tree")
            k = keys.Keys(Path(d) / "keys")
            k.make(sh, "capsule_sign")
            modes = [p.stat().st_mode & 0o777 for p in (k.folder, k.ed25519, k.enroll)]
            self.assertEqual(modes, [0o700, 0o600, 0o600])
            self.assertNotEqual(k.ed25519.read_bytes(), k.enroll.read_bytes())
            k.delete()
            self.assertFalse(k.folder.exists())


if __name__ == "__main__":
    unittest.main()

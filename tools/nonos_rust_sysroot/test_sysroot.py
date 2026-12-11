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
"""The sysroot: its spec is the target with the startup object named, the
nightly that builds it is the one the rustc of the drive is, the layout is where
rustc looks; with NONOS_SYSROOT_BUILD=1, built for real and a std program
compiled and linked through it with no -Zbuild-std."""

import json
import os
import subprocess
import tempfile
import unittest
from pathlib import Path
from unittest import mock

from nonos_rust_musl import pins
from nonos_rust_sysroot import sysroot

ROOT = Path(__file__).resolve().parent.parent.parent


class Spec(unittest.TestCase):
    def test_the_targets_spec_with_the_startup_object(self):
        theirs = json.loads((ROOT / "userland/x86_64-nonos-user.json").read_text())
        ours = sysroot.spec(ROOT)
        self.assertEqual({k: v for k, v in ours.items() if k != "post-link-objects"}, theirs)
        self.assertEqual(set(ours["post-link-objects"]), set(sysroot.KINDS))
        self.assertTrue(all(v == ["nonos_rt.o"] for v in ours["post-link-objects"].values()))

    def test_built_by_the_nightly_the_drive_runs(self):
        self.assertEqual(sysroot.channel(ROOT), f"nightly-{pins.NIGHTLY}")

    def test_every_rlib_but_the_seeds(self):
        names = ["libstd-1.rlib", "libcore-2.rlib", "libsysroot_seed-3.rlib", "libsysroot_seed.rlib",
                 "libstd-1.rmeta", "sysroot_seed.d"]
        self.assertEqual(sysroot.kept(names), ["libcore-2.rlib", "libstd-1.rlib"])


class Layout(unittest.TestCase):
    def test_laid_out_where_rustc_looks(self):
        def cargo(argv, cwd, env, check):
            self.assertIn("--target", argv)
            self.assertIn(sysroot.TARGET, argv)
            self.assertIn("-Cembed-bitcode=yes", env["RUSTFLAGS"])
            spec = json.loads((Path(env["RUST_TARGET_PATH"]) / f"{sysroot.TARGET}.json").read_text())
            self.assertIn("post-link-objects", spec)
            deps = Path(env["CARGO_TARGET_DIR"]) / sysroot.TARGET / "release/deps"
            deps.mkdir(parents=True)
            for n in ("libstd-a.rlib", "libcore-b.rlib", "libsysroot_seed-c.rlib"):
                (deps / n).write_bytes(n.encode())
        with tempfile.TemporaryDirectory() as t, mock.patch.object(sysroot, "layer_current", lambda r, e: True):
            rt = Path(t) / "nonos_rt.o"
            rt.write_bytes(b"rt")
            names = sysroot.build(Path(t) / "out", rt, ROOT, run=cargo)
            place = Path(t) / "out/lib/rustlib" / sysroot.TARGET
            self.assertEqual(names, ["libcore-b.rlib", "libstd-a.rlib"])
            self.assertEqual(sorted(os.listdir(place / "lib")), ["libcore-b.rlib", "libstd-a.rlib", "nonos_rt.o"])
            self.assertEqual(json.loads((place / "target.json").read_text()), sysroot.spec(ROOT))

    def test_no_startup_object_refused(self):
        with tempfile.TemporaryDirectory() as t, self.assertRaisesRegex(SystemExit, "make builds it"):
            sysroot.build(Path(t) / "out", Path(t) / "absent.o", ROOT)


@unittest.skipUnless(os.environ.get("NONOS_SYSROOT_BUILD") == "1", "builds std (NONOS_SYSROOT_BUILD=1)")
class Built(unittest.TestCase):
    def test_a_std_program_links_through_it_alone(self):
        with tempfile.TemporaryDirectory() as t:
            t = Path(t)
            sysroot.build(t / "root", ROOT / "target" / sysroot.RT, ROOT)
            (t / "main.rs").write_text('fn main() { println!("hello"); }\n')
            env = {**os.environ, "RUSTUP_TOOLCHAIN": sysroot.channel(ROOT)}
            subprocess.run(["rustc", "-Zunstable-options", "--edition", "2021", "--sysroot", str(t / "root"),
                            "--target", sysroot.TARGET, "-Copt-level=3", "-Cpanic=abort", str(t / "main.rs"),
                            "-o", str(t / "hello")], env=env, check=True)
            elf = (t / "hello").read_bytes()
            self.assertEqual(elf[:4], b"\x7fELF")
            self.assertEqual(int.from_bytes(elf[16:18], "little"), 3)  # ET_DYN: a static PIE
            app = t / "app"
            (app / "src").mkdir(parents=True)
            (app / "Cargo.toml").write_text('[package]\nname = "app"\nversion = "0.1.0"\nedition = "2021"\n'
                                            '[profile.release]\npanic = "abort"\nlto = true\n')
            (app / "src/main.rs").write_text('fn main() { println!("{:?}", std::env::args().count()); }\n')
            subprocess.run(["cargo", "build", "--release", "--offline", "--target", sysroot.TARGET], cwd=app,
                           env={**env, "RUSTFLAGS": f"-Zunstable-options --sysroot {t / 'root'}"}, check=True)
            self.assertTrue((app / "target" / sysroot.TARGET / "release/app").is_file())


if __name__ == "__main__":
    unittest.main()

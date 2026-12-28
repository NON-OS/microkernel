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
"""The reach of a change over a planted tree: a path dependency, a module
mounted by #[path] with its children, an include_str! file, a read after
CARGO_MANIFEST_DIR, a crate nested past userland/; and what a test reads at
run time: a whole top-level directory it walks, the paths it joins to the
root, and a walk walkers.txt keeps out."""

import os
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path
from unittest import mock

from . import affected, discover, inputs

TREE = {
    "lib/Cargo.toml": '[package]\nname = "lib"\n',
    "lib/src/lib.rs": "pub fn f() {}\n",
    "kern/src/gate/mod.rs": "mod part;\n",
    "kern/src/gate/part.rs": "",
    "kern/src/one.rs": "",
    "kern/table.txt": "",
    "u/a_proofs/Cargo.toml": '[package]\nname = "a"\n[dependencies]\nlib = { path = "../../lib" }\n',
    "u/a_proofs/src/lib.rs": (
        '#[path = "../../../kern/src/gate/mod.rs"]\nmod gate;\n'
        'const TREE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../lib");\n'),
    "u/b_proofs/Cargo.toml": '[package]\nname = "b"\n',
    "u/b_proofs/src/lib.rs": (
        '#[path = "../../../kern/src/one.rs"]\nmod one;\n'
        'const T: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../kern/table.txt"));\n'),
    "deep/x/c_proofs/Cargo.toml": '[package]\nname = "c"\n',
    "deep/x/c_proofs/src/lib.rs": "",
    "deep/x/c_proofs/fuzz/d_proofs/Cargo.toml": '[package]\nname = "d"\n',
}


class Reach(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name).resolve()
        for path, text in TREE.items():
            (self.root / path).parent.mkdir(parents=True, exist_ok=True)
            (self.root / path).write_text(text)

    def tearDown(self):
        self.tmp.cleanup()

    def names(self, *paths):
        hit = affected.reached(self.root, [self.root / p for p in paths])
        return sorted(c.dir.name for c in hit)

    def test_every_proofs_crate_is_found_but_fuzz(self):
        self.assertEqual([c.name for c in discover.crates(self.root)],
                         ["c_proofs", "a_proofs", "b_proofs"])

    def test_each_kind_of_input_reaches_its_crate(self):
        self.assertEqual(self.names("lib/src/lib.rs"), ["a_proofs"])
        self.assertEqual(self.names("kern/src/gate/part.rs"), ["a_proofs"])
        self.assertEqual(self.names("kern/src/one.rs"), ["b_proofs"])
        self.assertEqual(self.names("kern/table.txt"), ["b_proofs"])
        self.assertEqual(self.names("deep/x/c_proofs/src/lib.rs"), ["c_proofs"])

    def test_a_file_no_crate_mounts_reaches_none(self):
        self.assertEqual(self.names("kern/README.md", "docs/x.md"), [])

    def test_a_directory_takes_what_is_below_it_and_no_neighbour(self):
        self.assertEqual(self.names("lib/src/new/deep/x.rs"), ["a_proofs"])
        self.assertEqual(self.names("lib"), ["a_proofs"])
        self.assertEqual(self.names("library/src/lib.rs"), [])
        self.assertEqual(self.names("docs/x.md", "kern/table.txt"), ["b_proofs"])


LANES = '{"lib": "", "u/a_proofs+feat": "--features feat", "u/b_proofs": "--lib"}'


class Lanes(unittest.TestCase):
    """The lanes of the flake: the proof crates and every crate
    tools/nix/test-lanes.json names, a <dir>+<feature> key the crate again
    with the arguments the file gives it."""

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name).resolve()
        for path, text in {**TREE, "tools/nix/test-lanes.json": LANES}.items():
            (self.root / path).parent.mkdir(parents=True, exist_ok=True)
            (self.root / path).write_text(text)

    def tearDown(self):
        self.tmp.cleanup()

    def test_a_lane_of_the_file_is_one_whatever_its_name(self):
        lanes = {l.name: l for l in discover.lanes(self.root)}
        self.assertEqual(sorted(lanes), ["deep/x/c_proofs", "lib", "u/a_proofs", "u/a_proofs+feat", "u/b_proofs"])
        self.assertEqual(lanes["lib"], discover.Lane("lib", self.root / "lib", ()))
        self.assertEqual(lanes["u/a_proofs+feat"].dir, self.root / "u/a_proofs")
        self.assertEqual(lanes["u/a_proofs+feat"].args, ("--features", "feat"))
        self.assertEqual(lanes["u/b_proofs"].args, ("--lib",), "a proof crate takes its arguments too")

    def test_a_change_reaches_every_lane_whose_crate_reads_it(self):
        hit = affected.reached(self.root, [self.root / "lib/src/lib.rs"])
        self.assertEqual(sorted(l.name for l in hit), ["lib", "u/a_proofs", "u/a_proofs+feat"])
        hit = affected.reached(self.root, [self.root / "kern/table.txt"])
        self.assertEqual(sorted(l.name for l in hit), ["u/b_proofs"])

    def test_a_lane_runs_cargo_test_with_its_arguments_in_its_crate(self):
        from . import pool
        lane = discover.Lane("u/t_proofs+f", self.root / "u/t_proofs", ("--features", "f"))
        with mock.patch.object(pool.shutil, "which", lambda t: t):
            cmd = pool.command(self.root, lane, {self.root / "u/t_proofs"})
        self.assertEqual(cmd, ["cargo", "test", "--quiet", "--locked", "--features", "f"])
        with mock.patch.object(pool.shutil, "which", lambda t: None):
            self.assertEqual(pool.command(self.root, lane, {self.root / "u/t_proofs"})[0], "nix",
                             "a TPM crate is known by its directory")


WALKS = {
    "u/w_proofs/Cargo.toml": '[package]\nname = "w"\n',
    "u/w_proofs/src/lib.rs": 'const SRC: &str = "../../kern";\n',
    "u/r_proofs/Cargo.toml": '[package]\nname = "r"\n',
    "u/r_proofs/src/lib.rs": ('fn root() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../..") }\n'
                              'const TABLE: &str = "kern/table.txt";\nconst NONE: &str = "kern/gone.txt";\n'),
    "u/s_proofs/Cargo.toml": '[package]\nname = "s"\n',
    "u/s_proofs/src/lib.rs": 'const ROOT: &str = "../..";\nconst DOCS: &str = "docs";\n',
    "docs/x.md": "",
}


class Walks(unittest.TestCase):
    """What a test reads at run time: a crate that walks a top-level
    directory runs on any change below it, a crate that joins names to the
    root runs on those paths alone, and walkers.txt keeps a slow walk out
    with a reason, its stale lines refused."""

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name).resolve()
        for path, text in {**TREE, **WALKS}.items():
            (self.root / path).parent.mkdir(parents=True, exist_ok=True)
            (self.root / path).write_text(text)

    def tearDown(self):
        self.tmp.cleanup()

    def names(self, *paths):
        return sorted(c.dir.name for c in affected.reached(self.root, [self.root / p for p in paths]))

    def keep(self, text):
        at = self.root / inputs.WALKERS
        at.parent.mkdir(parents=True, exist_ok=True)
        at.write_text(text)

    def test_a_walked_directory_reaches_its_crate_from_any_file_below(self):
        self.assertEqual(self.names("kern/README.md"), ["w_proofs"])
        self.assertEqual(self.names("kern/src/one.rs"), ["b_proofs", "w_proofs"])
        self.assertEqual(self.names("docs/new/y.md"), ["s_proofs"])

    def test_a_name_joined_to_the_root_reaches_by_that_path_alone(self):
        self.assertEqual(self.names("kern/table.txt"), ["b_proofs", "r_proofs", "w_proofs"])
        self.assertNotIn("r_proofs", self.names("kern/src/gate/part.rs"))
        self.assertEqual(inputs.walked(self.root / "u/r_proofs", self.root), set())

    def test_a_named_walk_is_kept_out_and_a_stale_line_refused(self):
        self.keep("u/w_proofs kern slow once built\n")
        self.assertEqual(self.names("kern/README.md"), [])
        self.assertEqual(inputs.stale_walkers(self.root), [])
        self.keep("u/w_proofs kern slow once built\nu/r_proofs kern slow\nu/s_proofs docs\n")
        self.assertEqual(inputs.stale_walkers(self.root), [
            f"{inputs.WALKERS}: u/r_proofs walks kern/ no more, so its line goes",
            f"{inputs.WALKERS}: u/s_proofs docs gives no reason"])


@unittest.skipUnless((Path(__file__).resolve().parents[2] / "userland").is_dir(), "a copy of the tool alone")
class Tree(unittest.TestCase):
    def test_every_line_of_walkers_keeps_out_a_walk_of_this_tree(self):
        self.assertEqual(inputs.stale_walkers(Path(__file__).resolve().parents[2]), [])


@unittest.skipUnless(shutil.which("cargo"), "the lane is tested by cargo")
class LaneRuns(unittest.TestCase):
    """A crate the file names, no proof crate, whose test fails: a change it
    reads makes the gate run it, and the gate fails."""

    def test_a_failing_lane_of_the_file_fails_the_run(self):
        from . import __main__ as runner
        with tempfile.TemporaryDirectory() as d:
            root = Path(d).resolve()
            files = {
                "tools/nix/test-lanes.json": '{"tools/plain": ""}',
                "tools/nix/checks.nix": "  needsTpm = [ ];\n",
                "tools/plain/Cargo.toml": '[package]\nname = "plain"\nversion = "0.1.0"\nedition = "2021"\n',
                "tools/plain/src/lib.rs": "#[test]\nfn holds() { assert_eq!(1 + 1, 3); }\n",
            }
            for path, text in files.items():
                (root / path).parent.mkdir(parents=True, exist_ok=True)
                (root / path).write_text(text)
            subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=root / "tools/plain",
                           check=True, capture_output=True)
            lanes = affected.reached(root, [root / "tools/plain/src/lib.rs"])
            self.assertEqual([l.name for l in lanes], ["tools/plain"])
            env = {"NONOS_PROOFS_TARGET": str(root / "target"), "NONOS_PROOFS_STATE": str(root / "state")}
            with mock.patch.dict(os.environ, env), mock.patch("builtins.print"):
                self.assertEqual(runner.run(root, lanes, fresh=True), 1)


if __name__ == "__main__":
    unittest.main()


class Mounted(unittest.TestCase):
    """What a crate mounts as its own source, through the files it mounts,
    and not what its path dependencies hold: the crates the strict lint of
    a change reaches (nonos-ci/lint_changed.py)."""

    def test_mounts_followed_and_path_dependencies_left_out(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d).resolve()
            files = {
                "src/net/frame.rs": '#[path = "bits.rs"]\nmod bits;\n', "src/net/bits.rs": "",
                "dep/Cargo.toml": "[package]\n", "dep/src/lib.rs": '#[path = "../../src/far.rs"]\nmod far;\n',
                "src/far.rs": "",
                "p/Cargo.toml": '[package]\n[dependencies]\ndep = { path = "../dep" }\n',
                "p/src/lib.rs": '#[path = "../../src/net/frame.rs"]\nmod frame;\n',
            }
            for rel, text in files.items():
                (root / rel).parent.mkdir(parents=True, exist_ok=True)
                (root / rel).write_text(text)
            _, mounted = inputs.mounted(root / "p", root)
            self.assertEqual(sorted(f.relative_to(root).as_posix() for f in mounted),
                             ["src/net/bits.rs", "src/net/frame.rs"])


class TpmShell(unittest.TestCase):
    """A TPM crate runs directly only with both swtpm and tpm2-tools."""

    def run_with(self, present):
        from . import __main__ as runner
        root, crate = Path("/r"), Path("/r/u/tpm_proofs")
        with mock.patch.object(runner.shutil, "which", lambda t: t in present or None):
            return runner.command(root, crate, {crate})[0]

    def test_both_tools_run_cargo_and_either_missing_enters_the_shell(self):
        self.assertEqual(self.run_with({"swtpm", "tpm2_pcrextend"}), "cargo")
        self.assertEqual(self.run_with({"swtpm"}), "nix")
        self.assertEqual(self.run_with({"tpm2_pcrextend"}), "nix")
        self.assertEqual(self.run_with(set()), "nix")

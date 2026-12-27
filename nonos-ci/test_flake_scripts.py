# NONOS Operating System (AGPL-3.0-or-later)
"""flake_scripts.py runs every script a static check of the flake lists, says
each that fails and not only the first, and refuses a list it cannot read."""

import contextlib
import importlib.util
import io
import os
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
SPEC = importlib.util.spec_from_file_location("flake_scripts", os.path.join(HERE, "flake_scripts.py"))
fs = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(fs)

NIX = '''  staticChecks = {
    # verify.yml
    static-a = static "a" (scripts [
      "one.py --self-test" "one.py"
      # why the next is here
      "two.py 'a b'" "three.py"
    ]);
    static-b = static "b" (scripts [
      "one.py ${toString slugs}"
    ]);
    static-d = static "d" ("export PATH=${lib.getBin pkgs.openssl}/bin:$PATH\\n" + scripts [
      "one.py"
    ]);
    static-e = static "e" ("cd elsewhere\\n" + scripts [
      "one.py"
    ]);
  };
'''


class Listed(unittest.TestCase):
    def test_every_line_of_the_list_and_no_comment(self):
        self.assertEqual(fs.listed(NIX, "static-a"),
                         ["one.py --self-test", "one.py", "two.py 'a b'", "three.py"])

    def test_a_list_behind_its_path_is_read(self):
        self.assertEqual(fs.listed(NIX, "static-d"), ["one.py"])

    def test_a_list_it_cannot_run_or_find_is_refused(self):
        for name in ("static-b", "static-c", "static-e"):
            with self.assertRaises(SystemExit):
                fs.listed(NIX, name)

    def test_the_tree_has_the_list_the_gate_runs(self):
        with open(os.path.join(fs.ROOT, fs.CHECKS)) as f:
            text = f.read()
        for name in ("static-abi", "static-hygiene"):
            self.assertGreater(len(fs.listed(text, name)), 50)
        with open(os.path.join(HERE, "local-checks.sh")) as f:
            self.assertIn("python3 nonos-ci/flake_scripts.py static-abi\n", f.read())


class Run(unittest.TestCase):
    def test_each_failure_is_said_and_the_rest_still_run(self):
        with tempfile.TemporaryDirectory() as d:
            os.makedirs(os.path.join(d, "tools/nix"))
            with open(os.path.join(d, fs.CHECKS), "w") as f:
                f.write(NIX)
            for name, body in (("one", "import sys; sys.exit(len(sys.argv) - 1)"),
                               ("two", "import sys; open('ran', 'w'); assert sys.argv[1:] != ['a b'], 'planted'"),
                               ("three", "assert __import__('os').getcwd() == __import__('sys').path[0]")):
                with open(os.path.join(d, name + ".py"), "w") as f:
                    f.write(body)
            root, fs.ROOT = fs.ROOT, os.path.realpath(d)
            self.addCleanup(setattr, fs, "ROOT", root)
            said = io.StringIO()
            with contextlib.redirect_stdout(said):
                self.assertEqual(fs.main(["static-a"]), 1)
            self.assertTrue(os.path.exists(os.path.join(d, "ran")))
        said = said.getvalue()
        self.assertIn("::error::python3 one.py --self-test exits 1\n", said)
        self.assertIn("::error::python3 two.py 'a b' exits 1\n", said)
        self.assertIn("planted", said)
        self.assertNotIn("three.py exits", said)
        self.assertIn("4 scripts of static-a, 2 failed", said)


class Killed(unittest.TestCase):
    def test_a_script_ended_by_a_signal_is_judged_by_a_run_of_its_own(self):
        kill = "import os, sys; os.path.exists('seen') and sys.exit(%d); open('seen', 'w'); os.kill(os.getpid(), 9)"
        for code in (0, 1):
            with tempfile.TemporaryDirectory() as d:
                os.makedirs(os.path.join(d, "tools/nix"))
                with open(os.path.join(d, fs.CHECKS), "w") as f:
                    f.write(NIX)
                with open(os.path.join(d, "one.py"), "w") as f:
                    f.write(kill % code)
                root, fs.ROOT = fs.ROOT, d
                try:
                    with contextlib.redirect_stdout(io.StringIO()):
                        self.assertEqual(fs.main(["static-d"]), code)
                finally:
                    fs.ROOT = root


if __name__ == "__main__":
    unittest.main()

# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""nonos-crate-twice: one crate built twice on the host. What is compared
is each program, library and archive cargo leaves in the profile's output
directory, never its own state; two builds that agree pass, one file that
differs or is built once fails by name, and a build that fails or a crate
the tree does not hold compares nothing. With --tests, each test program
cargo reports is compared too, by its target."""

import contextlib
import json
import importlib.machinery
import importlib.util
import io
import os
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))

from nonos_crate_twice import cargo_command, outputs, profile_dir, test_programs, tested  # noqa: E402

TOOL = HERE.parent / "nonos-crate-twice"


def load():
    loader = importlib.machinery.SourceFileLoader("crate_twice", str(TOOL))
    spec = importlib.util.spec_from_loader("crate_twice", loader)
    module = importlib.util.module_from_spec(spec)
    loader.exec_module(module)
    return module


class Outputs(unittest.TestCase):
    def test_programs_and_libraries_count_and_cargo_state_does_not(self):
        with tempfile.TemporaryDirectory() as d:
            p = Path(d)
            for name, body, mode in [("tool", b"ELF", 0o755), ("libx.rlib", b"r", 0o644), ("libx.a", b"a", 0o644),
                                     ("tool.d", b"dep", 0o644), (".cargo-lock", b"", 0o644),
                                     ("notes", b"plain", 0o644), ("x.json", b"{}", 0o644)]:
                (p / name).write_bytes(body)
                os.chmod(p / name, mode)
            for sub in ("deps", "build", ".fingerprint", "incremental"):
                (p / sub).mkdir()
                (p / sub / "inner.rlib").write_bytes(b"i")
            got = outputs(p)
        self.assertEqual(sorted(got), ["libx.a", "libx.rlib", "tool"])
        self.assertEqual(len(got["tool"]), 64)

    def test_a_missing_directory_has_no_outputs(self):
        self.assertEqual(outputs("/no/such/dir"), {})

    def test_the_output_directory_of_each_profile(self):
        self.assertEqual(profile_dir("t", "release"), Path("t/release"))
        self.assertEqual(profile_dir("t", "dev"), Path("t/debug"))
        self.assertEqual(profile_dir("t", "release", "x86_64-unknown-uefi"), Path("t/x86_64-unknown-uefi/release"))

    def test_the_cargo_line_is_locked(self):
        self.assertEqual(cargo_command("a/Cargo.toml"),
                         ["cargo", "build", "--locked", "--manifest-path", "a/Cargo.toml", "--profile", "release"])
        self.assertEqual(cargo_command("a/Cargo.toml", "dev", "wasm32-unknown-unknown", ["--bin", "x"], True)[-5:],
                         ["--target", "wasm32-unknown-unknown", "--offline", "--bin", "x"])


class Tests(unittest.TestCase):
    def messages(self, d):
        lines = []
        for name, kind, test, exe in [("kernel_proofs", ["lib"], True, "kp-1"), ("caps", ["test"], True, "caps-2"),
                                      ("kernel_proofs", ["lib"], False, None), ("tool", ["bin"], False, "tool")]:
            path = None
            if exe:
                path = str(Path(d) / exe)
                Path(path).write_bytes(exe.encode())
            lines.append(json.dumps({"reason": "compiler-artifact", "target": {"name": name, "kind": kind},
                                     "profile": {"test": test}, "executable": path}))
        lines += [json.dumps({"reason": "build-finished", "success": True}), "not json"]
        return "\n".join(lines)

    def test_each_test_program_cargo_reports_is_named_by_its_target(self):
        with tempfile.TemporaryDirectory() as d:
            msgs = self.messages(d)
            self.assertEqual(sorted(test_programs(msgs)), ["test caps (test)", "test kernel_proofs (lib)"])
            got = tested(msgs)
        self.assertEqual(len(got["test caps (test)"]), 64)
        self.assertNotEqual(got["test caps (test)"], got["test kernel_proofs (lib)"])

    def test_the_cargo_line_of_tests_builds_and_does_not_run(self):
        self.assertEqual(cargo_command("a/Cargo.toml", tests=True)[:6],
                         ["cargo", "test", "--no-run", "--message-format=json-render-diagnostics", "--locked", "--manifest-path"])


class Verdict(unittest.TestCase):
    def setUp(self):
        self.tool = load()

    def run_with(self, maps, crate="userland/nonos_hash", args=()):
        out = io.StringIO()
        with mock.patch.object(self.tool, "build", side_effect=maps), \
                tempfile.TemporaryDirectory() as d, contextlib.redirect_stdout(out), \
                contextlib.redirect_stderr(io.StringIO()):
            code = self.tool.main([crate, "--work", d, *args])
        return code, out.getvalue()

    def test_two_builds_that_agree_pass(self):
        code, out = self.run_with([{"libx.rlib": "a" * 64}, {"libx.rlib": "a" * 64}])
        self.assertEqual(code, 0)
        self.assertIn("REPRO: 1 files identical", out)

    def test_a_file_that_differs_or_is_built_once_fails_by_name(self):
        code, out = self.run_with([{"tool": "a" * 64, "libx.rlib": "c" * 64}, {"tool": "b" * 64}])
        self.assertEqual(code, 1)
        self.assertIn("differs: tool", out)
        self.assertIn("built once: libx.rlib", out)

    def test_a_test_program_that_differs_fails_by_name(self):
        code, out = self.run_with([{"test caps (test)": "a" * 64}, {"test caps (test)": "b" * 64}], args=["--tests"])
        self.assertEqual(code, 1)
        self.assertIn("differs: test caps (test)", out)

    def test_a_failed_build_compares_nothing(self):
        code, out = self.run_with([{"libx.rlib": "a" * 64}, None])
        self.assertEqual(code, 2)
        self.assertIn("a build failed, nothing compared", out)

    def test_a_crate_the_tree_does_not_hold_is_refused(self):
        code, _ = self.run_with([], crate="no/such/crate")
        self.assertEqual(code, 2)


if __name__ == "__main__":
    unittest.main()

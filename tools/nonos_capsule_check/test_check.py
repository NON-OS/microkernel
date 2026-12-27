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

"""The capsule check: which capsules a change reaches, the flags of the
check, and what cargo's answer means. A type error fails; an input only the
image build makes is named and unchecked, never passed; a build script
that wants one only for a release build is checked again in the debug
profile. With NONOS_CAPSULE_CHECK_LIVE=1 a real capsule-shaped crate is
checked for x86_64-nonos-user, once whole, once with a type error, and
once behind a build script that stops only for a release build."""

import contextlib
import io
import os
import shutil
import subprocess
import tempfile
import unittest
import unittest.mock
from pathlib import Path

from tools.nonos_capsule_check import __main__ as cli
from tools.nonos_capsule_check import check

ROOT = Path(__file__).resolve().parents[2]

# rustc's short form, as `cargo check --message-format=short` prints it.
TYPE_ERROR = ("src/main.rs:9:18: error[E0308]: mismatched types\n"
              "error: could not compile `nonos_capsule_x` (bin \"x\") due to 1 previous error\n")
NO_FILE = ("src/logo.rs:3:28: error: couldn't read `src/../../../target/logo.bin`: No such file or directory (os error 2)\n"
           "error: could not compile `nonos_capsule_y` (bin \"y\") due to 1 previous error\n")
NO_ENV = ("src/build.rs:4:20: error: environment variable `NONOS_PERIODIC_CACHE` not defined at compile time\n"
          "error: could not compile `nonos_capsule_z` (bin \"z\") due to 1 previous error\n")
GUARD = ("error: failed to run custom build command for `nonos_linux_policy v0.1.0 (/t)`\n\nCaused by:\n"
         "  --- stderr\n  nonos_linux_policy: NONOS_LINUX_USERLAND is not set, so the vendor table would be empty\n")


def crate(d, name, deps=(), body="fn main() {}\n"):
    (d / name / "src").mkdir(parents=True)
    lines = [f'[package]\nname = "{name}"\nversion = "0.1.0"\nedition = "2021"\n\n[dependencies]\n']
    lines += [f'{n} = {{ path = "../{n}" }}\n' for n in deps]
    (d / name / "Cargo.toml").write_text("".join(lines))
    (d / name / "src" / "main.rs").write_text(body)


class Verdict(unittest.TestCase):
    def test_a_type_error_fails(self):
        state, detail = check.verdict(101, TYPE_ERROR)
        self.assertEqual(state, "failed")
        self.assertIn("mismatched types", detail)

    def test_an_input_only_the_image_makes_is_named_and_unchecked(self):
        self.assertEqual(check.verdict(101, NO_FILE), ("unchecked", "src/../../../target/logo.bin"))
        self.assertEqual(check.verdict(101, NO_ENV), ("unchecked", "NONOS_PERIODIC_CACHE"))

    def test_a_build_script_that_wants_a_variable_of_the_image_build_is_unchecked(self):
        out = ("error: failed to run custom build command for `nonos_linux_policy v0.1.0 (/t)`\n\nCaused by:\n"
               "  --- stderr\n  nonos_linux_policy: NONOS_LINUX_USERLAND is not set, so the vendor table would be empty\n")
        self.assertEqual(check.verdict(101, out), ("unchecked", "NONOS_LINUX_USERLAND"))
        self.assertEqual(check.verdict(101, out.replace(" is not set", " failed"))[0], "failed")

    def test_a_std_capsule_without_the_nonos_platform_layer_is_unchecked(self):
        e = {"dir": "userland/capsule_settings", "build_std": "std,panic_abort"}
        with tempfile.TemporaryDirectory() as t:
            bare = subprocess.CompletedProcess([], 0, stdout=t + "\n", stderr="")
            with unittest.mock.patch.object(check.subprocess, "run", return_value=bare):
                self.assertIn("NONOS std platform layer", check.std_layer(ROOT, e))
                (Path(t) / check.PAL).mkdir(parents=True)
                self.assertIsNone(check.std_layer(ROOT, e))
        self.assertIsNone(check.std_layer(ROOT, dict(e, build_std="core,alloc")))

    def test_a_missing_input_beside_a_real_error_still_fails(self):
        self.assertEqual(check.verdict(101, NO_FILE + TYPE_ERROR)[0], "failed")

    def test_only_a_build_script_wanting_a_variable_is_tried_in_the_debug_profile(self):
        self.assertTrue(check.release_only(101, GUARD))
        self.assertFalse(check.release_only(101, NO_ENV), "env! reads it in any profile")
        self.assertFalse(check.release_only(101, NO_FILE))
        self.assertFalse(check.release_only(101, GUARD + TYPE_ERROR))
        self.assertFalse(check.release_only(101, GUARD + NO_ENV), "env! would still want its variable")
        self.assertFalse(check.release_only(101, GUARD.replace(" is not set", " failed")))
        self.assertFalse(check.release_only(0, GUARD))

    def test_a_failure_with_no_error_line_fails(self):
        self.assertEqual(check.verdict(101, "")[0], "failed")
        self.assertEqual(check.verdict(0, TYPE_ERROR), ("passed", ""))


class Reach(unittest.TestCase):
    def test_a_capsule_is_reached_through_its_own_tree_and_its_path_dependencies(self):
        with tempfile.TemporaryDirectory() as t:
            d = Path(t).resolve()
            crate(d, "lib_a")
            crate(d, "capsule_b", deps=["lib_a"])
            crate(d, "capsule_c")
            entries = [{"slug": "b", "dir": "capsule_b"}, {"slug": "c", "dir": "capsule_c"}]
            touch = lambda p: [e["slug"] for e in check.reached(d, entries, [d / p])]
            self.assertEqual(touch("lib_a/src/main.rs"), ["b"])
            self.assertEqual(touch("capsule_c/src/main.rs"), ["c"])
            self.assertEqual(touch("capsule_b/Cargo.toml"), ["b"])
            self.assertEqual(touch("README.md"), [])

    def test_the_catalogue_rows_are_the_compiled_ones_for_the_target(self):
        rows = check.capsules(ROOT)
        self.assertTrue(rows)
        self.assertTrue(all(e["target"] == "x86_64-nonos-user" and not e["prebuilt"] for e in rows))
        self.assertIn("net-sockets", {e["slug"] for e in rows})

    def test_the_check_takes_the_flags_the_flake_builds_with(self):
        e = {"build_std": "core,alloc", "build_std_features": "compiler-builtins-mem", "cargo_features": "devnet"}
        cmd = check.command(ROOT, e)
        self.assertEqual(cmd[:2], ["cargo", "check"])
        for want in ("--release", "-Zbuild-std=core,alloc", "-Zbuild-std-features=compiler-builtins-mem",
                     str(ROOT / "userland" / "x86_64-nonos-user.json")):
            self.assertIn(want, cmd)
        self.assertEqual(cmd[cmd.index("--features") + 1], "devnet")
        self.assertIn('curve25519_dalek_backend="serial"', check.environment("/t")["RUSTFLAGS"])

    def test_the_debug_check_drops_only_release_and_is_no_flake_build(self):
        e = {"build_std": "core,alloc", "build_std_features": "", "cargo_features": ""}
        self.assertEqual([a for a in check.command(ROOT, e) if a != "--release"], check.command(ROOT, e, False))
        self.assertNotIn("--release", check.command(ROOT, e, False))
        with unittest.mock.patch.dict(os.environ, {"NONOS_IN_FLAKE": "1"}):
            self.assertEqual(check.environment("/t")["NONOS_IN_FLAKE"], "1")
            debug = check.environment("/t", False)
            self.assertNotIn("NONOS_IN_FLAKE", debug)
            self.assertEqual(debug["CARGO_TARGET_DIR"], "/t")


class Retry(unittest.TestCase):
    E = {"slug": "linux", "dir": "userland/capsule_linux", "build_std": "core,alloc",
         "build_std_features": "", "cargo_features": ""}

    def checked(self, release_answer, debug_answer):
        asked = []

        def attempt(root, e, target_dir, timeout, release):
            asked.append(release)
            return release_answer if release else debug_answer
        with unittest.mock.patch.object(cli, "attempt", attempt), \
                unittest.mock.patch.object(check, "std_layer", lambda root, e: None):
            [(_, state, detail, _)] = cli.run(ROOT, [self.E], 1, 60)
        return state, detail, asked

    def test_a_capsule_the_guard_stops_in_release_passes_in_the_debug_profile_and_says_so(self):
        self.assertEqual(self.checked((101, GUARD), (0, "")), ("passed", check.DEBUG, [True, False]))

    def test_an_error_the_debug_profile_finds_fails_and_says_where(self):
        state, detail, asked = self.checked((101, GUARD), (101, TYPE_ERROR))
        self.assertEqual((state, asked), ("failed", [True, False]))
        self.assertTrue(detail.startswith("in the debug profile:\n"))
        self.assertIn("mismatched types", detail)

    def test_still_wanting_an_input_in_debug_stays_unchecked(self):
        self.assertEqual(self.checked((101, GUARD), (101, NO_ENV)), ("unchecked", "NONOS_PERIODIC_CACHE", [True, False]))

    def test_each_try_runs_cargo_in_its_own_profile(self):
        seen = []

        def run(cmd, cwd, env, **kw):
            seen.append(("--release" in cmd, env.get("NONOS_IN_FLAKE"), env["CARGO_TARGET_DIR"]))
            return subprocess.CompletedProcess(cmd, 101, stdout="out", stderr="err")
        with unittest.mock.patch.object(cli.subprocess, "run", run), \
                unittest.mock.patch.dict(os.environ, {"NONOS_IN_FLAKE": "1"}):
            self.assertEqual(cli.attempt(ROOT, self.E, "/w", 60, True), (101, "outerr"))
            cli.attempt(ROOT, self.E, "/w", 60, False)
        self.assertEqual(seen, [(True, "1", "/w"), (False, None, "/w")])

    def test_any_other_answer_is_not_tried_again(self):
        self.assertEqual(self.checked((101, NO_ENV), (0, "")), ("unchecked", "NONOS_PERIODIC_CACHE", [True]))
        self.assertEqual(self.checked((0, ""), (101, TYPE_ERROR)), ("passed", "", [True]))
        self.assertEqual(self.checked((101, TYPE_ERROR), (0, ""))[::2], ("failed", [True]))


class Exit(unittest.TestCase):
    def outcome(self, state, detail=""):
        def fake(root, entries, jobs, timeout):
            return [(e, state, detail, 1.0) for e in entries]
        out = io.StringIO()
        with unittest.mock.patch.object(cli, "run", fake), contextlib.redirect_stdout(out):
            rc = cli.main(["--slug", "net-sockets", "--jobs", "1"])
        return rc, out.getvalue()

    def test_a_failed_capsule_fails_the_step(self):
        rc, out = self.outcome("failed", "src/main.rs:9:18: error[E0308]: mismatched types")
        self.assertEqual(rc, 1)
        self.assertIn("FAIL net-sockets", out)
        self.assertIn("mismatched types", out)

    def test_an_unchecked_capsule_is_named_and_not_counted_as_passed(self):
        rc, out = self.outcome("unchecked", "NONOS_LINUX_USERLAND")
        self.assertIn("unchecked net-sockets: needs NONOS_LINUX_USERLAND", out)
        self.assertIn("0 passed, 1 unchecked, 0 failed", out)
        self.assertEqual(rc, 0)

    def test_a_capsule_passed_in_the_debug_profile_says_so_and_counts_as_passed(self):
        rc, out = self.outcome("passed", check.DEBUG)
        self.assertIn("ok   net-sockets (1 s, checked in the debug profile)", out)
        self.assertIn("1 passed, 0 unchecked, 0 failed", out)
        self.assertIn("ok   net-sockets (1 s)\n", self.outcome("passed")[1])
        self.assertEqual(rc, 0)


class Gate(unittest.TestCase):
    def test_the_gate_runs_the_check_on_the_unit(self):
        text = (ROOT / "nonos-ci/local-checks.sh").read_text()
        self.assertIn('step "capsules build for their target" python3 -m tools.nonos_capsule_check --base "$base"', text)


@unittest.skipUnless(os.environ.get("NONOS_CAPSULE_CHECK_LIVE") == "1" and shutil.which("cargo"),
                     "set NONOS_CAPSULE_CHECK_LIVE=1 to check a crate for x86_64-nonos-user")
class Live(unittest.TestCase):
    BODY = ('#![no_std]\n#![no_main]\n'
            '#[panic_handler]\nfn panic(_: &core::panic::PanicInfo) -> ! { loop {} }\n'
            '#[no_mangle]\npub extern "C" fn _start() -> ! { let n: u32 = NUMBER; let _ = n; loop {} }\n')

    # A build script that stops for a variable in a release build only, as
    # nonos_linux_policy's guard does without NONOS_LINUX_USERLAND.
    GUARD_RS = ('fn main() { if std::env::var("PROFILE").as_deref() == Ok("release") '
                '{ eprintln!("NONOS_LIVE_TABLE is not set"); std::process::exit(1); } }\n')

    def check_one(self, number, guarded=False):
        with tempfile.TemporaryDirectory(dir=ROOT / "target") as t:
            d = Path(t)
            crate(d, "capsule_live", body=self.BODY.replace("NUMBER", number))
            if guarded:
                (d / "capsule_live" / "build.rs").write_text(self.GUARD_RS)
            with open(d / "capsule_live" / "Cargo.toml", "a") as f:
                f.write('\n[profile.release]\npanic = "abort"\n[profile.dev]\npanic = "abort"\n')
            e = {"slug": "live", "dir": str((d / "capsule_live").relative_to(ROOT)), "build_std": "core,alloc",
                 "build_std_features": "compiler-builtins-mem", "cargo_features": ""}
            [(_, state, detail, _)] = cli.run(ROOT, [e], 1, 600)
            return state, detail

    def test_a_capsule_with_a_type_error_is_caught(self):
        self.assertEqual(self.check_one("7")[0], "passed")
        state, detail = self.check_one('"seven"')
        self.assertEqual(state, "failed")
        self.assertIn("mismatched types", detail)

    def test_a_capsule_its_build_script_stops_in_release_is_checked_in_debug(self):
        self.assertEqual(self.check_one("7", guarded=True), ("passed", check.DEBUG))
        state, detail = self.check_one('"seven"', guarded=True)
        self.assertEqual(state, "failed")
        self.assertIn("in the debug profile", detail)
        self.assertIn("mismatched types", detail)


if __name__ == "__main__":
    unittest.main()

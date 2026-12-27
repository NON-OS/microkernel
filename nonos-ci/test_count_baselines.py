# NONOS Operating System (AGPL-3.0-or-later)
"""The shrink-only counts (nonos-ci/count-baselines.sh) on a planted tree:
each count at its baseline passes, one over it fails by name, alone as the
local gate runs it and sourced as the static checks run it, which go on."""

import os
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
APPS = ("capsule_setup_wizard", "capsule_desktop_shell", "capsule_terminal", "capsule_city")
BASELINES = {
    "cfg-target-arch-count.txt": 0, "crate-mem-uses.txt": 0, "crate-sched-uses.txt": 0,
    "arch-x86_64-uses.txt": 0, "current-pid-writers.txt": 1, "memory-virt-uses.txt": 0,
    "tlb-local-callers.txt": 0, **{f"design-colour-literals-{a}.txt": 0 for a in APPS},
}
WRITER = "CURRENT_PID.store(pid, Ordering::SeqCst);\n"


class Counts(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)
        for f in ("count-baselines.sh", "check-baseline.sh"):
            (self.root / "nonos-ci").mkdir(exist_ok=True)
            shutil.copy2(ROOT / "nonos-ci" / f, self.root / "nonos-ci" / f)
        (self.root / "nonos-ci/baselines").mkdir()
        for name, n in BASELINES.items():
            (self.root / "nonos-ci/baselines" / name).write_text(f"{n}\n")
        (self.root / "src/sched").mkdir(parents=True)
        (self.root / "src/sched/stray.rs").write_text(WRITER)
        for a in APPS:
            (self.root / f"userland/{a}/src").mkdir(parents=True)
            (self.root / f"userland/{a}/src/lib.rs").write_text("const A: u32 = 7;\n")

    def tearDown(self):
        self.tmp.cleanup()

    def alone(self):
        return subprocess.run(["bash", "nonos-ci/count-baselines.sh"], cwd=self.root, capture_output=True, text=True)

    def test_at_the_baselines_it_passes(self):
        r = self.alone()
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertIn("[CURRENT_PID writers outside scheduler/core] baseline=1 actual=1", r.stdout)
        self.assertEqual(r.stdout.count("] baseline="), len(BASELINES))

    def test_a_second_pid_writer_fails_by_name(self):
        (self.root / "src/fs.rs").write_text(WRITER)
        r = self.alone()
        self.assertEqual(r.returncode, 1)
        self.assertIn("baseline exceeded for 'CURRENT_PID writers outside scheduler/core'", r.stderr)

    def test_a_colour_literal_fails_its_app(self):
        (self.root / "userland/capsule_city/src/lib.rs").write_text("const C: u32 = 0xFF20_3040;\n")
        r = self.alone()
        self.assertEqual(r.returncode, 1)
        self.assertIn("baseline exceeded for 'capsule_city colour literals outside the design system'", r.stderr)

    def test_sourced_it_marks_the_run_failed_and_the_run_goes_on(self):
        (self.root / "src/fs.rs").write_text(WRITER)
        script = ('set -euo pipefail; fail=0; helper=nonos-ci/check-baseline.sh; baselines_dir=nonos-ci/baselines\n'
                  'run_baseline() { if ! bash "${helper}" "$1" "$2" "$3"; then fail=1; fi; }\n'
                  'source nonos-ci/count-baselines.sh\necho "went on fail=${fail}"\n')
        r = subprocess.run(["bash", "-c", script], cwd=self.root, capture_output=True, text=True)
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertIn("went on fail=1", r.stdout)

    def test_the_static_checks_take_them_from_the_script(self):
        text = (ROOT / "nonos-ci/run-static-checks.sh").read_text()
        self.assertIn("\nsource nonos-ci/count-baselines.sh\n", text)
        self.assertNotIn("current_pid_writers=", text, "a count is in one place")
        local = (ROOT / "nonos-ci/local-checks.sh").read_text()
        self.assertIn("bash nonos-ci/count-baselines.sh", local)


if __name__ == "__main__":
    unittest.main()

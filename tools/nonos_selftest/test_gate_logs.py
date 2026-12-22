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

"""tools/kvm-host/gate.sh keeps the logs and the report of the self-test
beside its summary, and none from a run before. The gate runs in a scratch
repository with make and every other step a stand-in; nothing boots."""

import os
import shutil
import subprocess
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
GATE = os.path.join(HERE, "..", "kvm-host", "gate.sh")

# make selftest writes the lane logs and the report as the self-test does.
MAKE = """#!/bin/sh
if [ "$1" = selftest ]; then
    mkdir -p target/selftest && echo '[ATTACK] linux-fs-escape refused' > target/selftest/linux.log
    echo 'every attack refused' > target/selftest/report.txt
fi
exit 0
"""


def git(cwd, *args):
    subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=nobody", "-c", "commit.gpgsign=false",
                    *args], cwd=cwd, check=True, capture_output=True)


@unittest.skipUnless(shutil.which("git"), "the gate checks its commit out with git")
class GateKeepsSelftestLogs(unittest.TestCase):
    def run_gate(self, stale):
        top = tempfile.mkdtemp()
        self.addCleanup(shutil.rmtree, top)
        repo, bin_dir, out = (os.path.join(top, d) for d in ("repo", "bin", "out"))
        os.makedirs(os.path.join(repo, "tools", "kvm-host"))
        os.makedirs(os.path.join(repo, "nonos-ci"))
        os.makedirs(bin_dir)
        shutil.copy(GATE, os.path.join(repo, "tools", "kvm-host", "gate.sh"))
        for path, body in (("nonos-ci/run-static-checks.sh", "#!/bin/sh\nexit 0\n"),
                           ("tools/nonos-city-gate", "#!/bin/sh\nexit 0\n")):
            with open(os.path.join(repo, path), "w") as f:
                f.write(body)
            os.chmod(os.path.join(repo, path), 0o755)
        with open(os.path.join(repo, ".gitignore"), "w") as f:
            f.write("target/\n")
        with open(os.path.join(bin_dir, "make"), "w") as f:
            f.write(MAKE)
        os.chmod(os.path.join(bin_dir, "make"), 0o755)
        git(repo, "init", "-q")
        git(repo, "add", "-A")
        git(repo, "commit", "-q", "-m", "c")
        git(repo, "remote", "add", "origin", repo)
        if stale:
            os.makedirs(os.path.join(repo, "target", "selftest"))
            with open(os.path.join(repo, "target", "selftest", "capsule.log"), "w") as f:
                f.write("from a run before\n")
        env = dict(os.environ, PATH=bin_dir + os.pathsep + os.environ["PATH"],
                   NONOS_GATE_RESULTS=out, NONOS_GATE_MIN_FREE_GB="0")
        subprocess.run(["bash", "tools/kvm-host/gate.sh", "HEAD"], cwd=repo, env=env,
                       capture_output=True, check=True)
        (short,) = os.listdir(out)
        return os.path.join(out, short)

    def test_the_lane_logs_and_report_are_kept(self):
        res = self.run_gate(stale=False)
        with open(os.path.join(res, "selftest", "linux.log")) as f:
            self.assertIn("linux-fs-escape", f.read())
        self.assertTrue(os.path.isfile(os.path.join(res, "selftest", "report.txt")))
        with open(os.path.join(res, "summary.txt")) as f:
            self.assertIn("selftest passed", f.read())

    def test_a_log_from_a_run_before_is_not_kept(self):
        res = self.run_gate(stale=True)
        self.assertFalse(os.path.exists(os.path.join(res, "selftest", "capsule.log")))


if __name__ == "__main__":
    unittest.main()

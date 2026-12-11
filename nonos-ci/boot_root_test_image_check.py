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
"""The boot-root record, both directions (mk/00-config.mk, NONOS_TEST_IMAGE).

A build without the switch takes the committed release record only for the
root it names and refuses any other root. A test image (NONOS_TEST_IMAGE=1)
never takes the committed record: it reaches the scratch path, which signs
with DEVICE_POLICY_KEY. Only the selftest make lanes set the switch.

The rule is run for real, in a scratch target directory, against a root of
its own: no key is read and the committed record is not changed. Run inside
the shell of the flake (NONOS_IN_FLAKE set), where make reads mk/.
"""
import os
import subprocess
import sys
import tempfile

RECORD = "nonos-data/trust/policy/boot_root.approval"
# The selftest make lanes: boots.py attest lane, and the linux lane,
# which lives in linux_lane.py since 21f0dd5d1c.
SETTERS = {"tools/nonos_selftest/boots.py", "tools/nonos_selftest/linux_lane.py", "mk/00-config.mk"}
READERS = {"nonos-ci/boot_root_test_image_check.py", "tools/nonos_selftest/test_plan.py"}


def record_rule(root, target, attest_root, extra):
    """make nonos-mk-boot-root-record against `attest_root`: (rc, output)."""
    cmd = ["make", "--no-print-directory", "-C", root, "nonos-mk-boot-root-record",
           f"TARGET_DIR={target}", f"BOOTLOADER_ATTEST_ROOT_BIN={attest_root}",
           f"DEVICE_POLICY_KEY={os.path.join(target, 'no-policy-key.pem')}", *extra]
    out = subprocess.run(cmd, capture_output=True, text=True, check=False)
    return out.returncode, out.stdout + out.stderr


def problems(root):
    with open(os.path.join(root, RECORD), "rb") as f:
        named = f.read(32)
    with tempfile.TemporaryDirectory() as t:
        other, same = os.path.join(t, "other.bin"), os.path.join(t, "same.bin")
        with open(other, "wb") as f:
            f.write(bytes(b ^ 0xFF for b in named))
        with open(same, "wb") as f:
            f.write(named)
        rc, out = record_rule(root, t, other, [])
        if rc == 0 or "names another bootloader root" not in out:
            yield f"a build without the switch took the release record for another root (rc {rc})"
        rc, out = record_rule(root, t, same, [])
        if rc != 0 or "the signed release record" not in out:
            yield f"a build without the switch refused the release record for its own root (rc {rc})"
        rc, out = record_rule(root, t, other, ["NONOS_TEST_IMAGE=1"])
        if "names another" in out or "the signed release record" in out or "scratch" not in out:
            yield "a test image did not take the scratch path"
    with open(os.path.join(root, RECORD), "rb") as f:
        if f.read(32) != named:
            yield "the committed release record changed"
    files = subprocess.run(["git", "-C", root, "grep", "-l", "NONOS_TEST_IMAGE"],
                           capture_output=True, text=True, check=False).stdout.split()
    for path in sorted(set(files) - SETTERS - READERS):
        if not path.startswith("docs/"):
            yield f"{path} names NONOS_TEST_IMAGE: only the selftest's make lanes set it"


def main():
    if not os.environ.get("NONOS_IN_FLAKE"):
        print("boot-root-test-image: run inside nix develop", file=sys.stderr)
        return 2
    root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    found = list(problems(root))
    for p in found:
        print("boot-root-test-image: " + p, file=sys.stderr)
    if found:
        return 1
    print("boot-root-test-image: another root refused, its own root taken, a test image signs scratch")
    return 0


if __name__ == "__main__":
    sys.exit(main())

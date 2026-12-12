# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""tools/audit_scope.py: the scope table and the freeze match the tree, a
source in no area stops the tool, and one changed byte of any source
changes the freeze. The line counts are those of `wc -l`."""

import os
import shutil
import subprocess
import sys

import pytest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "tools"))
import audit_scope  # noqa: E402


def test_the_table_and_the_freeze_match_the_tree():
    out = subprocess.run([sys.executable, "-I", os.path.join(audit_scope.VYPER, "tools", "audit_scope.py"),
                          "--check"], capture_output=True, text=True)
    assert out.returncode == 0, out.stdout + out.stderr
    check = subprocess.run(["sha256sum", "--strict", "-c", "docs/audit-freeze.sha256"],
                           cwd=audit_scope.VYPER, capture_output=True, text=True)
    assert check.returncode == 0, check.stdout
    named = {line.split()[1] for line in open(audit_scope.FREEZE)}
    assert named == {"src/" + n for n in os.listdir(audit_scope.SRC) if n.endswith((".vy", ".vyi"))}


def test_the_lines_are_those_of_wc(tmp_path):
    for area, files in audit_scope.areas():
        wc = subprocess.run(["wc", "-l", *files], cwd=audit_scope.SRC, capture_output=True,
                            text=True, check=True).stdout.split()
        total = int(wc[-2]) if len(files) > 1 else int(wc[0])
        assert sum(audit_scope.lines(audit_scope.SRC, n) for n in files) == total, area


def test_a_source_in_no_area_stops_the_tool(tmp_path):
    src = tmp_path / "src"
    shutil.copytree(audit_scope.SRC, src)
    (src / "rogue.vy").write_text("# pragma version 0.4.3\n")
    with pytest.raises(SystemExit, match="rogue.vy is in 0 areas"):
        audit_scope.areas(str(src))


def test_one_changed_byte_changes_the_freeze(tmp_path):
    src = tmp_path / "src"
    shutil.copytree(audit_scope.SRC, src)
    before = audit_scope.freeze(str(src))
    path = src / "block_mix.vy"
    body = path.read_bytes()
    path.write_bytes(body.replace(b"PROOF_BLOCKS: public(constant(uint256)) = 128",
                                  b"PROOF_BLOCKS: public(constant(uint256)) = 129"))
    after = audit_scope.freeze(str(src))
    changed = [a for a, b in zip(before.splitlines(), after.splitlines()) if a != b]
    assert len(changed) == 1 and changed[0].endswith("src/block_mix.vy")

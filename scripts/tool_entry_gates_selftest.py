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
"""Plant each revert the check of tool entries must catch into a copy of the
tree it reads, and hold the check to failing on every one and passing on the
copy as it is."""

import shutil
import tempfile
from pathlib import Path

from tool_entry_gates_scan import BAKED_APPS

LANG = "src/userspace/tool_capsules/lang_tests.rs"
NIX = "tools/nix/config.nix"
GATE = 'all(feature = "nonos-dev-attest", feature = "nonos-capsule-{}")'
GO_STD = "userland/capsule_go_std/Capsule.mk"
TESTS = "src/userspace/tool_capsules/compiled_tests.rs"
DEV = "CAPSULE_DEV_ONLY           := 1"
# The go-std entry under its feature alone, with go-std made development-only
# by another form than `:=`: the gate is still demanded.
GO_STD_ALONE = (TESTS, GATE.format("go-std"), 'feature = "nonos-capsule-go-std"')
FORMS = [(f"go-std set by {form!r}, its entry under its feature alone",
          [(GO_STD, DEV, f"CAPSULE_DEV_ONLY {form} {value}".rstrip()), GO_STD_ALONE])
         for form, value in (("=", "1"), ("?=", "1"), ("+=", "1"), ("::=", "1"),
                             (":=", "0"), ("!=", "echo 1"))]
FORMS.append(("go-std set by export, its entry under its feature alone",
              [(GO_STD, DEV, "export " + DEV), GO_STD_ALONE]))
# (what is planted, [(file, text, replacement), ...])
PLANTS = [(what, [(rel, old, new)]) for what, rel, old, new in [
    ("go-test baked row under its feature alone", BAKED_APPS,
     GATE.format("go-test"), 'feature = "nonos-capsule-go-test"'),
    ("rustc-test baked row under its feature alone", BAKED_APPS,
     GATE.format("rustc-test"), 'feature = "nonos-capsule-rustc-test"'),
    ("go-test entry under its feature alone", LANG,
     GATE.format("go-test"), 'feature = "nonos-capsule-go-test"'),
    ("go-test out of the development-only features", NIX,
     ' "nonos-capsule-go-test"\n', "\n"),
    ("go-test entry on port 5268", LANG, '"tool.go-test",\n            5270,',
     '"tool.go-test",\n            5268,'),
    ("rustc-test entry on port 5268", LANG, '"tool.rustc-test",\n            5264,',
     '"tool.rustc-test",\n            5268,'),
    ("go-test reply on port 5269", LANG, '"endpoint.tool.go-test.reply",\n            5271,',
     '"endpoint.tool.go-test.reply",\n            5269,'),
    ("go-test entry naming the binary of go-std", LANG, '"go-test",\n            super',
     '"go-std",\n            super'),
    ("go-test with no baked row", BAKED_APPS, '("tool.go-test", "systems.nonos.tool.go-test"),', ""),
]] + FORMS


def plant(tmp: Path, edits) -> dict:
    """Make each edit in the copy at tmp; the texts as they were, to put back,
    or None when a text to replace is not there."""
    was = {}
    for rel, old, new in edits:
        text = (tmp / rel).read_text()
        if old not in text:
            for back, orig in was.items():
                (tmp / back).write_text(orig)
            return None
        was.setdefault(rel, text)
        (tmp / rel).write_text(text.replace(old, new, 1))
    return was


def restore(tmp: Path, was: dict) -> None:
    for rel, text in was.items():
        (tmp / rel).write_text(text)

def copy(src: Path, dst: Path) -> None:
    for rel in [BAKED_APPS, NIX, *(p.relative_to(src).as_posix() for p in
                (src / "src/userspace/tool_capsules").rglob("*.rs"))]:
        (dst / rel).parent.mkdir(parents=True, exist_ok=True)
        shutil.copy(src / rel, dst / rel)
    for mk in src.glob("userland/*/Capsule.mk"):
        (dst / "userland" / mk.parent.name).mkdir(parents=True, exist_ok=True)
        shutil.copy(mk, dst / "userland" / mk.parent.name / "Capsule.mk")


def self_test(check, root: Path) -> int:
    bad = []
    with tempfile.TemporaryDirectory() as d:
        tmp = Path(d)
        copy(root, tmp)
        if check(tmp) != 0:
            bad.append("the copy as it is fails")
        for what, edits in PLANTS:
            was = plant(tmp, edits)
            if was is None:
                bad.append(f"{what}: a text to replace is not found")
                continue
            if check(tmp) == 0:
                bad.append(f"{what}: not caught")
            restore(tmp, was)
    for b in bad:
        print(f"tool-entry-gates: self-test: {b}")
    print(f"tool-entry-gates: self-test {'failed' if bad else 'passed'}: {len(PLANTS)} plants")
    return 1 if bad else 0

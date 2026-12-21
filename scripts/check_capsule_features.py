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
"""Hold a capsule binary to the feature set it was built with (nonos-mk/capsule.mk).

The stage lane (mk/43-store-stage.mk) adds a cargo feature to the installer;
a binary built in one lane and reused in the other would carry the wrong
loader. capsule.mk keeps the last feature set in a stamp file, rewritten only
when the set changes, and makes the stamp a prerequisite of the binary. This
check builds a decoy capsule with the real capsule.mk and a cargo that only
records the call, and fails unless:
  - a first build runs cargo;
  - a second build with the same features runs nothing;
  - a build with another feature set runs cargo, and so does the way back;
  - mk/43-store-stage.mk still sets installer_CARGO_FEATURES, which the
    stamp reads, and refuses a prebuilt installer (NONOS_CAPSULE_BINS).
--self-test proves each rule bites on a mutant of capsule.mk.
"""

import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MK = "nonos-mk/capsule.mk"
STAGE, REFUSE_BINS = "mk/43-store-stage.mk", "$(if $(NONOS_CAPSULE_BINS),$(error"
CAPSULE = """CAPSULE_SLUG             := fake
CAPSULE_HANDLE           := test.fake
CAPSULE_DOMAIN           := systems.nonos
CAPSULE_DIR              := userland/capsule_fake
CAPSULE_BIN_NAME         := fake
CAPSULE_NAMESPACE        := systems.nonos.test.fake
CAPSULE_SERVICE_ENDPOINT := service:1:test.fake
CAPSULE_REPLY_ENDPOINT   := reply:2:endpoint.test.fake.reply
CAPSULE_REQUIRED_CAPS    := 0x1
include nonos-mk/capsule.mk
"""
# The decoy cargo only counts its calls: the rule under test is make's, not cargo's.
MAKEFILE = "CARGO := echo built >> $(CURDIR)/calls; true\ninclude userland/capsule_fake/Capsule.mk\nbin: $(fake_BIN)\n"
# (extra make arguments, whether cargo must run)
STEPS = [([], True), ([], False), (["fake_CARGO_FEATURES=nonos-staged-load"], True),
         (["fake_CARGO_FEATURES=nonos-staged-load"], False), ([], True)]


def builds(mk_text: str) -> list:
    out = []
    with tempfile.TemporaryDirectory() as d:
        tree = Path(d)
        crate = tree / "userland/capsule_fake"
        (crate / "src").mkdir(parents=True)
        (crate / "target/x86_64-nonos-user/release").mkdir(parents=True)
        (crate / "src/main.rs").write_text("fn main() {}\n")
        (crate / "Cargo.toml").write_text("")
        (crate / "Capsule.mk").write_text(CAPSULE)
        (tree / "nonos-mk").mkdir()
        (tree / MK).write_text(mk_text)
        (tree / "Makefile").write_text(MAKEFILE)
        calls = tree / "calls"
        for i, (args, want) in enumerate(STEPS):
            before = calls.read_text().count("built") if calls.exists() else 0
            run = subprocess.run(["make", "-s", "-C", d, "bin", *args], capture_output=True, text=True, check=False)
            if run.returncode != 0:
                return out + [f"step {i + 1} ({' '.join(args) or 'default features'}): make failed: {run.stderr.strip()}"]
            ran = (calls.read_text().count("built") if calls.exists() else 0) > before
            if ran != want:
                said = "rebuilt with an unchanged feature set" if ran else "kept a binary built with another feature set"
                out.append(f"step {i + 1} ({' '.join(args) or 'default features'}): {said}")
    return out


def faults(root: Path) -> list:
    out = builds((root / MK).read_text())
    if not all(any(ln.startswith(s) for ln in (root / STAGE).read_text().splitlines()) for s in ("installer_CARGO_FEATURES :=", REFUSE_BINS)):
        out.append(f"{STAGE}: the lane no longer sets installer_CARGO_FEATURES or refuses NONOS_CAPSULE_BINS")
    return out


MUTANTS = [
    ("$$($(1)_FEATURES_STAMP) | $$($(1)_EXTRA_ORDER_DEPS)", "| $$($(1)_EXTRA_ORDER_DEPS)"),
    ("$$($(1)_FEATURES_STAMP): nonos-mk-features-force", "$$($(1)_FEATURES_STAMP):"),
    ("[ -f \"$$@\" ] && [ \"$$$$(cat \"$$@\")\" = \"$$$$want\" ] || ", ""),
]


def self_test() -> int:
    text = (ROOT / MK).read_text()
    assert builds(text) == [], f"self-test: capsule.mk as it is fails: {builds(text)}"
    for old, new in MUTANTS:
        assert text.count(old) == 1, f"self-test: mutant {old!r} applies {text.count(old)} times"
        mutant = text.replace(old, new)
        assert builds(mutant), f"self-test: mutant {new!r} passed"
    print(f"capsule-features: self-test bites on each of {len(MUTANTS)} mutants")
    return 0


def main(argv) -> int:
    if shutil.which("make") is None:
        print("capsule-features: FAIL, make is not on PATH", file=sys.stderr)
        return 1
    if "--self-test" in argv:
        return self_test()
    found = faults(ROOT)
    for f in found:
        print(f"capsule-features: {f}", file=sys.stderr)
    print(f"capsule-features: {'FAIL' if found else 'ok'}, a capsule rebuilds when its feature set changes")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

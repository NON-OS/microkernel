# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify it under
# the terms of the GNU Affero General Public License as published by the Free
# Software Foundation, either version 3 of the License, or (at your option) any
# later version. See <https://www.gnu.org/licenses/>.
#
# The assumption table cannot fall behind: a headline theorem added to
# Axioms.lean, with its axiom line in the profile, and the table not
# regenerated, makes scripts/assumptions.py --check fail; so does a theorem
# listed without its axiom line. Run by scripts/check_axioms.sh with the
# profile it just made: python3 scripts/test_assumptions.py PROFILE.
import re
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
GEN = HERE / "assumptions.py"
# The theorem list check_axioms prints: Axioms.lean, then the admission registry.
AXIOMS = [HERE.parent / "Axioms.lean", HERE.parent / "AxiomsAdmission.lean"]


def check(profile_text, axioms_text):
    with tempfile.TemporaryDirectory() as d:
        prof, ax = Path(d) / "profile", Path(d) / "Axioms.lean"
        prof.write_text(profile_text)
        ax.write_text(axioms_text)
        return subprocess.run([sys.executable, str(GEN), str(prof), "--check", "--axioms", str(ax)],
                              capture_output=True, text=True).returncode


def main():
    profile = Path(sys.argv[1]).read_text()
    axioms = "".join(p.read_text() for p in AXIOMS if p.exists())
    assert check(profile, axioms) == 0, "the committed table is not current"
    # A theorem added (a second listing of an existing one stands for it).
    first = re.search(r"^#print axioms (\S+)$", axioms, re.M).group(1)
    line = next(l for l in profile.splitlines() if l.startswith(f"'{first}'"))
    added = check(profile + line + "\n", axioms + f"#print axioms {first}\n")
    assert added != 0, "a theorem added without regenerating passed"
    # A theorem listed without its axiom line.
    assert check(profile, axioms + f"#print axioms {first}\n") != 0, "a missing axiom line passed"
    print("test_assumptions: ok")


main()

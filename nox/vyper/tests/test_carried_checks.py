# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""N2: every halmos check of the compiled bytecode either runs in CI
(tools/run_halmos.sh) or is carried by a check that does and by named
Lean theorems that are proved. A check that falls out of CI without a
carrier fails here, and so does a carrier theorem that is renamed, lost,
or rests on an axiom beyond the standard three. The checks that run under
the integer solver (tools/halmos_solver.sh) keep their carriers, and the
controls that solver must not prove stay in the run."""

import json
import os
import re
from glob import glob

HERE = os.path.dirname(os.path.abspath(__file__))
VYPER = os.path.join(HERE, "..")
REPO = os.path.join(VYPER, "..", "..")
STANDARD = {"propext", "Quot.sound", "Classical.choice"}

REWARD = ["Formal.Nox.Reward.distribute", "Formal.Nox.Reward.leave",
          "Formal.Nox.Reward.pending_le_owed"]
# Run in CI under the integer solver, and carried all the same: the CI
# check on the same bytecode each leans on, and the Lean theorems.
WIDE = {
    "check_split_team": ("check_split_is_lean_parts", ["Formal.Nox.team_bounds"]),
    "check_split_creators": ("check_split_is_lean_parts", ["Formal.Nox.creators_bounds"]),
    "check_split_work": ("check_split_is_lean_parts", ["Formal.Nox.work_bounds"]),
    "check_slash_two_covered": ("check_slash_two_accounted", REWARD),
}
# The check no solver closed: carried only.
CARRIED = {
    "check_slash_three_covered": ("check_slash_three_accounted", REWARD),
}
CONTROLS = ["control_split_work_bound", "control_slash_two_strict"]


def runner():
    return open(os.path.join(VYPER, "tools", "run_halmos.sh")).read()


def defined():
    out = set()
    for f in glob(os.path.join(VYPER, "symbolic", "test", "*.t.sol")):
        out |= set(re.findall(r"function (check_\w+)", open(f).read()))
    return out


def in_ci():
    """The --function patterns run_halmos.sh passes; halmos matches a
    check whose name starts with one."""
    return set(re.findall(r"\bcheck_\w+", runner()))


def runs(check, patterns):
    return any(check.startswith(p) for p in patterns)


def test_every_check_runs_in_ci_or_is_carried():
    patterns = in_ci()
    loose = sorted(c for c in defined() if not runs(c, patterns) and c not in CARRIED)
    assert loose == [], f"halmos checks neither in CI nor carried: {loose}"
    for check, (companion, _) in CARRIED.items():
        assert check in defined(), f"{check} is carried but no longer defined"
        assert not runs(check, patterns), f"{check} runs in CI now: drop it from CARRIED"
        assert runs(companion, patterns), f"{companion}, which carries {check}, is not in CI"


def test_the_integer_solver_checks_run_with_their_controls():
    text, patterns = runner(), in_ci()
    wide = re.search(r"^wide=\(([^)]*)\)", text, re.M).group(1).split()
    assert sorted(wide) == sorted(WIDE), wide
    for check, (companion, _) in WIDE.items():
        assert check in defined(), f"{check} is no longer defined"
        assert runs(companion, patterns), f"{companion}, which carries {check}, is not in CI"
    sources = "".join(open(f).read() for f in glob(os.path.join(VYPER, "symbolic", "test", "*.t.sol")))
    for control in CONTROLS:
        assert f"function {control}(" in sources, f"{control} is no longer defined"
        assert f"--function {control} --solver-command" in text, f"{control} left the run"
    assert 'grep -q "\\[FAIL\\]" <<<"$line" || ! grep -q "Counterexample"' in text
    assert 'grep -qE "\\[(FAIL|TIMEOUT)\\]" <<<"$line"' in text


def test_every_carrier_theorem_is_proved_on_standard_axioms():
    g = json.load(open(os.path.join(REPO, "formal", "graph-formal.json")))
    assert g["status"] == {"proved": len(g["graph"])}, g["status"]
    by_name = {n["name"]: n for n in g["graph"]}
    for check, (_, theorems) in {**WIDE, **CARRIED}.items():
        for t in theorems:
            assert t in by_name, f"{t}, which carries {check}, is not in the proof graph"
            assert by_name[t]["kind"] == "theorem", t
            assert set(by_name[t]["axioms"]) <= STANDARD, (t, by_name[t]["axioms"])


def verification_pages():
    """docs/verification.md and every page it links to, the way a reader
    reaches them."""
    docs = os.path.join(VYPER, "docs")
    index = open(os.path.join(docs, "verification.md")).read()
    linked = re.findall(r"\]\((verification-[\w-]+\.md)\)", index)
    return index + "".join(open(os.path.join(docs, f)).read() for f in linked)


def test_the_verification_page_names_each_carrier():
    page = verification_pages()
    for check, (companion, theorems) in {**WIDE, **CARRIED}.items():
        assert check in page and companion in page, check
        for t in theorems:
            assert t.rsplit(".", 1)[-1] in page, f"verification.md does not name {t}"
    for control in CONTROLS:
        assert control in page, f"verification.md does not name {control}"

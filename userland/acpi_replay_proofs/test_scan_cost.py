# NONOS Operating System (AGPL-3.0-or-later)
"""scan_cost.py's reading of the program's rows, its comparison and its default commit.

    python3 -m pytest -q userland/acpi_replay_proofs/test_scan_cost.py
"""

import importlib.util
import os
import subprocess
from pathlib import Path

HERE = Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location("scan_cost", HERE / "scan_cost.py")
scan_cost = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(scan_cost)

ROWS = "machine\tstep\tfastest_us\tcount\nA\tload\t100\t2\nA\tini\t40\t3\nB\tload\t10\t1\n"


def test_rows_read_by_machine_and_step():
    assert scan_cost.parse(ROWS) == {("A", "load"): (100, 2), ("A", "ini"): (40, 3), ("B", "load"): (10, 1)}


def test_each_row_its_fastest_round():
    rounds = [{("A", "load"): (120, 2)}, {("A", "load"): (100, 2)}, {("A", "load"): (130, 2)}]
    assert scan_cost.fastest(rounds) == {("A", "load"): (100, 2)}


def test_steps_in_scan_order_then_totals():
    before = scan_cost.parse(ROWS)
    after = {("A", "load"): (110, 2), ("A", "ini"): (40, 4), ("B", "load"): (10, 1)}
    rows = scan_cost.compare(before, after)
    assert [r[:2] for r in rows] == [
        ("A", "load"),
        ("A", "ini"),
        ("B", "load"),
        ("A", "total"),
        ("B", "total"),
        ("corpus", "total"),
    ]
    assert rows[0][2:5] == (100, 110, "+10.0%")
    assert rows[1][5] == "count 3 -> 4", "a step that found other work says so"
    assert rows[-1][2:5] == (150, 160, "+6.7%")


def test_no_change_of_a_zero():
    assert scan_cost.change(0, 5) == "n/a"


def test_before_is_the_last_commit_of_the_day_before(tmp_path):
    env = dict(os.environ, GIT_CONFIG_GLOBAL=os.devnull, GIT_CONFIG_NOSYSTEM="1", TZ="Pacific/Kiritimati")

    def git(*args, when=None):
        e = dict(env, GIT_AUTHOR_DATE=when or "", GIT_COMMITTER_DATE=when or "")
        out = subprocess.run(["git", "-C", str(tmp_path), *args], env=e, check=True, capture_output=True, text=True)
        return out.stdout.strip()

    git("init", "-q")
    shas = []
    for when in ["2026-01-01T10:00:00Z", "2026-01-01T23:00:00Z", "2026-01-02T01:00:00Z", "2026-01-02T09:00:00Z"]:
        git("-c", "user.name=t", "-c", "user.email=t@t", "commit", "-q", "--allow-empty", "-m", when, when=when)
        shas.append(git("rev-parse", "HEAD"))
    assert scan_cost.start_of_day(tmp_path, shas[3]) == shas[1]

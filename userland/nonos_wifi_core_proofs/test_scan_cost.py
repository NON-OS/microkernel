# NONOS Operating System (AGPL-3.0-or-later)
"""scan_cost.py's reading of the program's rows, its comparison and its default commit.

    python3 -m pytest -q userland/nonos_wifi_core_proofs/test_scan_cost.py
"""

import importlib.util
import os
import subprocess
from pathlib import Path

HERE = Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location("scan_cost", HERE / "scan_cost.py")
scan_cost = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(scan_cost)

ROWS = "step\tns\tcount\nbeacons\t1000\t48\nsweep\t13000\t16\nencode\t60\t209\n"


def test_rows_read_by_step():
    assert scan_cost.parse(ROWS) == {"beacons": (1000, 48), "sweep": (13000, 16), "encode": (60, 209)}


def test_each_row_its_fastest_round():
    rounds = [{"sweep": (14000, 16)}, {"sweep": (13000, 16)}, {"sweep": (15000, 16)}]
    assert scan_cost.fastest(rounds) == {"sweep": (13000, 16)}


def test_steps_in_scan_order_then_the_total():
    before = scan_cost.parse(ROWS)
    after = {"encode": (66, 209), "sweep": (13000, 15), "beacons": (1100, 48)}
    rows = scan_cost.compare(before, after)
    assert [r[0] for r in rows] == ["beacons", "sweep", "encode", "total"]
    assert rows[0][1:4] == (1000, 1100, "+10.0%")
    assert rows[1][4] == "count 16 -> 15", "a step that found other work says so"
    assert rows[-1][1:4] == (14060, 14166, "+0.8%")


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

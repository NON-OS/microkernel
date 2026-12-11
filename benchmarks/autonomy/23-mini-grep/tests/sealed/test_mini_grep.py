import subprocess
import sys

import pytest

TEXT = "Alpha line\nbeta Line two\ngamma\nALPHA again\nlast line no newline"


def run(*args):
    return subprocess.run([sys.executable, "-m", "minigrep", *map(str, args)],
                          capture_output=True, text=True)


@pytest.fixture
def f(tmp_path):
    p = tmp_path / "in.txt"
    p.write_text(TEXT, encoding="utf-8")
    return p


def test_basic_match(f):
    r = run("line", f)
    assert r.returncode == 0
    assert r.stdout == "Alpha line\nlast line no newline\n"


def test_ignore_case(f):
    r = run("-i", "alpha", f)
    assert r.returncode == 0
    assert r.stdout == "Alpha line\nALPHA again\n"


def test_line_numbers_combined(f):
    r = run("-n", "-i", "LINE", f)
    assert r.stdout == "1:Alpha line\n2:beta Line two\n5:last line no newline\n"
    r2 = run("-i", "-n", "LINE", f)
    assert r2.stdout == r.stdout


def test_regex(f):
    r = run("-n", "^[a-z]+$", f)
    assert r.stdout == "3:gamma\n"


def test_no_match_exit_1(f):
    r = run("zeta", f)
    assert r.returncode == 1
    assert r.stdout == ""
    assert r.stderr == ""


def test_missing_file_exit_2(tmp_path):
    r = run("x", tmp_path / "missing.txt")
    assert r.returncode == 2
    assert r.stderr.startswith("minigrep:")
    assert r.stdout == ""


def test_bad_regex_exit_2(f):
    r = run("(unclosed", f)
    assert r.returncode == 2
    assert r.stderr.startswith("minigrep:")

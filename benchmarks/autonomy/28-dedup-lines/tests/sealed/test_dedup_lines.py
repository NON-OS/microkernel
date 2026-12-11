import subprocess
import sys

import pytest

TEXT = "apple\nBanana\napple\nbanana\n\ncherry\n\nAPPLE\nbanana"


def run(*args):
    return subprocess.run([sys.executable, "-m", "dedup", *map(str, args)],
                          capture_output=True, text=True)


@pytest.fixture
def f(tmp_path):
    p = tmp_path / "in.txt"
    p.write_text(TEXT, encoding="utf-8")
    return p


def test_keeps_first_occurrence_order(f):
    r = run(f)
    assert r.returncode == 0
    assert r.stdout == "apple\nBanana\nbanana\n\ncherry\nAPPLE\n"


def test_ignore_case(f):
    r = run(f, "-i")
    assert r.stdout == "apple\nBanana\n\ncherry\n"


def test_counts(f):
    assert run(f, "-c").stdout == "2\tapple\n1\tBanana\n2\tbanana\n2\t\n1\tcherry\n1\tAPPLE\n"
    assert run("-c", "-i", f).stdout == "3\tapple\n3\tBanana\n2\t\n1\tcherry\n"


def test_output_file(f, tmp_path):
    out = tmp_path / "out.txt"
    r = run(f, "-o", out)
    assert r.returncode == 0
    assert r.stdout == ""
    assert out.read_text(encoding="utf-8") == "apple\nBanana\nbanana\n\ncherry\nAPPLE\n"


def test_crlf_and_empty(tmp_path):
    p = tmp_path / "crlf.txt"
    p.write_bytes(b"x\r\ny\r\nx\r\n")
    assert run(p).stdout == "x\ny\n"
    e = tmp_path / "empty.txt"
    e.write_bytes(b"")
    r = run(e)
    assert r.returncode == 0 and r.stdout == ""


def test_missing_file(tmp_path):
    r = run(tmp_path / "nope.txt")
    assert r.returncode == 1
    assert r.stderr.startswith("dedup:")

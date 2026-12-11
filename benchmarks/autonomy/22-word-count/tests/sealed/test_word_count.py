import subprocess
import sys


def run(*args):
    return subprocess.run([sys.executable, "-m", "pywc", *map(str, args)],
                          capture_output=True, text=True)


def test_all_counts_default(tmp_path):
    f = tmp_path / "a.txt"
    f.write_bytes(b"hello world\nfoo  bar baz\n")
    r = run(f)
    assert r.returncode == 0
    assert r.stdout == f"2 5 25 {f}\n"


def test_selected_flags_keep_order(tmp_path):
    f = tmp_path / "a.txt"
    f.write_bytes(b"one two\nthree")
    assert run("-c", "-l", f).stdout == f"1 13 {f}\n"
    assert run("-w", f).stdout == f"3 {f}\n"


def test_no_trailing_newline_and_unicode_bytes(tmp_path):
    f = tmp_path / "u.txt"
    f.write_bytes("café\tx".encode("utf-8"))
    r = run(f)
    assert r.stdout == f"0 2 7 {f}\n"


def test_multiple_files_total(tmp_path):
    a = tmp_path / "a"
    b = tmp_path / "b"
    a.write_bytes(b"x y\n")
    b.write_bytes(b"\n\nz\n")
    r = run("-l", "-w", a, b)
    assert r.returncode == 0
    assert r.stdout == f"1 2 {a}\n3 1 {b}\n4 3 total\n"


def test_empty_file(tmp_path):
    e = tmp_path / "empty"
    e.write_bytes(b"")
    assert run(e).stdout == f"0 0 0 {e}\n"


def test_missing_file(tmp_path):
    a = tmp_path / "a"
    a.write_bytes(b"one\n")
    missing = tmp_path / "nope"
    r = run(a, missing)
    assert r.returncode == 1
    assert f"pywc: {missing}: No such file" in r.stderr
    assert r.stdout == f"1 1 4 {a}\n1 1 4 total\n"

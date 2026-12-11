import subprocess
import sys


def run(db, *args):
    return subprocess.run([sys.executable, "-m", "todo", "--db", str(db), *args],
                          capture_output=True, text=True)


def test_empty_list(tmp_path):
    r = run(tmp_path / "db.json", "list")
    assert r.returncode == 0
    assert r.stdout == "no tasks\n"


def test_add_and_list(tmp_path):
    db = tmp_path / "db.json"
    r = run(db, "add", "buy milk")
    assert r.returncode == 0 and r.stdout == "added 1\n"
    r = run(db, "add", "write report")
    assert r.returncode == 0 and r.stdout == "added 2\n"
    assert db.exists()
    r = run(db, "list")
    assert r.returncode == 0
    assert r.stdout == "1 [ ] buy milk\n2 [ ] write report\n"


def test_done_marks_task(tmp_path):
    db = tmp_path / "db.json"
    run(db, "add", "a")
    run(db, "add", "b")
    r = run(db, "done", "2")
    assert r.returncode == 0 and r.stdout == "done 2\n"
    r = run(db, "list")
    assert r.stdout == "1 [ ] a\n2 [x] b\n"


def test_done_unknown_id(tmp_path):
    db = tmp_path / "db.json"
    run(db, "add", "a")
    before = db.read_text()
    r = run(db, "done", "7")
    assert r.returncode == 1
    assert "error: no task 7" in r.stderr
    assert r.stdout == ""
    assert db.read_text() == before


def test_separate_dbs(tmp_path):
    run(tmp_path / "one.json", "add", "only here")
    r = run(tmp_path / "two.json", "list")
    assert r.stdout == "no tasks\n"
    r = run(tmp_path / "one.json", "list")
    assert r.stdout == "1 [ ] only here\n"


def test_ids_increase_after_done(tmp_path):
    db = tmp_path / "db.json"
    run(db, "add", "x")
    run(db, "done", "1")
    r = run(db, "add", "y")
    assert r.stdout == "added 2\n"
    assert run(db, "list").stdout == "1 [x] x\n2 [ ] y\n"

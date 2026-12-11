import subprocess
import sys

import pytest

SCHEMA = """host str required
port int required

debug bool
ratio float
name str
"""


def run(*args):
    return subprocess.run([sys.executable, "-m", "cfgcheck", *map(str, args)],
                          capture_output=True, text=True)


@pytest.fixture
def schema(tmp_path):
    p = tmp_path / "schema.txt"
    p.write_text(SCHEMA)
    return p


def cfg(tmp_path, text):
    p = tmp_path / "app.conf"
    p.write_text(text)
    return p


def test_valid_config(tmp_path, schema):
    c = cfg(tmp_path, "# main\nhost = example.org\n\n  port=8080\ndebug = true\nratio = 0.75\nname = a = b\n")
    r = run(c, schema)
    assert r.returncode == 0
    assert r.stdout == "OK\n"


def test_minimal_valid(tmp_path, schema):
    r = run(cfg(tmp_path, "port = -3\nhost =\n"), schema)
    assert r.returncode == 0 and r.stdout == "OK\n"


def test_type_errors(tmp_path, schema):
    c = cfg(tmp_path, "host = h\nport = 80.5\ndebug = True\nratio = 1e3\n")
    r = run(c, schema)
    assert r.returncode == 1
    assert r.stdout == "line 2: port: expected int\nline 3: debug: expected bool\n"


def test_all_error_kinds_in_order(tmp_path, schema):
    c = cfg(tmp_path, "just words\nhost = a\ncolour = red\nhost = b\n = 5\nratio = fast\n")
    r = run(c, schema)
    assert r.returncode == 1
    assert r.stdout == (
        "line 1: malformed\n"
        "line 3: unknown key colour\n"
        "line 4: duplicate key host\n"
        "line 5: malformed\n"
        "line 6: ratio: expected float\n"
        "missing required key port\n"
    )


def test_missing_required_schema_order(tmp_path, schema):
    r = run(cfg(tmp_path, "# empty\n"), schema)
    assert r.returncode == 1
    assert r.stdout == "missing required key host\nmissing required key port\n"


def test_duplicate_reported_once_and_not_retyped(tmp_path, schema):
    r = run(cfg(tmp_path, "host=a\nport=1\nport=x\n"), schema)
    assert r.returncode == 1
    assert r.stdout == "line 3: duplicate key port\n"


def test_unreadable_files(tmp_path, schema):
    r = run(tmp_path / "missing.conf", schema)
    assert r.returncode == 2
    assert r.stderr.startswith("error:")
    assert r.stdout == ""
    r = run(cfg(tmp_path, "host=a\n"), tmp_path / "missing.schema")
    assert r.returncode == 2
    assert r.stderr.startswith("error:")

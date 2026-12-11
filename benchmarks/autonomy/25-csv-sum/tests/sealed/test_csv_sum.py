import subprocess
import sys


def run(*args):
    return subprocess.run([sys.executable, "-m", "csvsum", *map(str, args)],
                          capture_output=True, text=True)


def write(tmp_path, text, name="data.csv"):
    p = tmp_path / name
    p.write_text(text)
    return p


def test_basic_sum(tmp_path):
    f = write(tmp_path, "name,qty,price\napple,3,1.25\npear,4,0.5\nfig,10,2\n")
    r = run(f, "qty")
    assert r.returncode == 0
    assert r.stdout == "17.00\n"
    assert run(f, "price").stdout == "3.75\n"


def test_quoted_and_negative(tmp_path):
    f = write(tmp_path, 'label,amount\n"a, b",-1.5\n"c",  2.25 \n')
    r = run(f, "amount")
    assert r.returncode == 0
    assert r.stdout == "0.75\n"


def test_blank_cells_skipped(tmp_path):
    f = write(tmp_path, "k,v\na,1\nb,\nc,  \nd,2.5\n")
    assert run(f, "v").stdout == "3.50\n"


def test_empty_column_is_zero(tmp_path):
    f = write(tmp_path, "k,v\n")
    r = run(f, "v")
    assert r.returncode == 0 and r.stdout == "0.00\n"


def test_custom_delimiter(tmp_path):
    f = write(tmp_path, "a;b\n1,5;2\n3;4\n", "semi.csv")
    r = run(f, "b", "--delimiter", ";")
    assert r.stdout == "6.00\n"
    r = run("--delimiter", ";", f, "b")
    assert r.stdout == "6.00\n"


def test_unknown_column(tmp_path):
    f = write(tmp_path, "a,b\n1,2\n")
    r = run(f, "c")
    assert r.returncode == 1
    assert r.stdout == ""
    assert "error: no column c" in r.stderr


def test_bad_value_reports_row(tmp_path):
    f = write(tmp_path, "a,b\n1,2\n3,x7\n")
    r = run(f, "b")
    assert r.returncode == 1
    assert r.stdout == ""
    assert "error: row 2: bad value 'x7'" in r.stderr

import subprocess
import sys

import pytest


def run(*args):
    return subprocess.run([sys.executable, "-m", "unitconv", *map(str, args)],
                          capture_output=True, text=True)


@pytest.mark.parametrize("args,out", [
    (("1", "mi", "km"), "1.6093 km"),
    (("12", "in", "ft"), "1 ft"),
    (("2.5", "km", "m"), "2500 m"),
    (("30", "cm", "mm"), "300 mm"),
])
def test_length(args, out):
    r = run(*args)
    assert r.returncode == 0
    assert r.stdout == out + "\n"


def test_mass():
    assert run("1", "kg", "lb").stdout == "2.2046 lb\n"
    assert run("16", "oz", "lb").stdout == "1 lb\n"
    assert run("500", "g", "kg").stdout == "0.5 kg\n"


def test_temperature():
    assert run("100", "C", "F").stdout == "212 F\n"
    assert run("-40", "F", "C").stdout == "-40 C\n"
    assert run("0", "K", "C").stdout == "-273.15 C\n"
    assert run("32", "F", "K").stdout == "273.15 K\n"


def test_negative_zero_and_tiny():
    assert run("32", "F", "C").stdout == "0 C\n"
    assert run("-0.00001", "m", "km").stdout == "0 km\n"


def test_incompatible_units():
    r = run("1", "kg", "m")
    assert r.returncode == 2
    assert r.stderr.startswith("error:")
    assert r.stdout == ""


def test_unknown_unit_and_bad_value():
    r = run("1", "parsec", "m")
    assert r.returncode == 2 and r.stderr.startswith("error:")
    r = run("abc", "m", "km")
    assert r.returncode == 2 and r.stderr.startswith("error:")
    r = run("1", "M", "km")
    assert r.returncode == 2

import pytest

from csvstats import column_stats

CSV = "name,age,score\nann,30,1.5\nbob,40,\ncy,20,4.5\n"


def test_basic_stats():
    s = column_stats(CSV, "age")
    assert s["count"] == 3
    assert s["min"] == 20.0 and s["max"] == 40.0
    assert s["sum"] == pytest.approx(90.0)
    assert s["mean"] == pytest.approx(30.0)
    assert isinstance(s["count"], int)
    assert isinstance(s["min"], float)


def test_skips_empty_and_short_rows():
    s = column_stats(CSV + "dan\n", "score")
    assert s["count"] == 2
    assert s["mean"] == pytest.approx(3.0)
    assert s == {"count": 2, "min": 1.5, "max": 4.5, "mean": 3.0, "sum": 6.0}


def test_quoted_fields_and_whitespace():
    text = 'city,pop\n"Paris, FR", 2100\nRome,"  2800 "\n'
    s = column_stats(text, "pop")
    assert s["count"] == 2
    assert s["max"] == 2800.0


def test_unknown_column():
    with pytest.raises(KeyError):
        column_stats(CSV, "height")


def test_non_numeric_reports_line():
    text = "a\n1\n2\nx\n"
    with pytest.raises(ValueError) as e:
        column_stats(text, "a")
    assert "4" in str(e.value)


def test_no_values_or_no_header():
    with pytest.raises(ValueError):
        column_stats("a,b\n,1\n", "a")
    with pytest.raises(ValueError):
        column_stats("", "a")

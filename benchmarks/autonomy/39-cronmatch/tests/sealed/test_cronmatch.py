from datetime import datetime

import pytest

from cronmatch.fields import parse_field, CronError
from cronmatch.schedule import Schedule


def test_parse_field_forms():
    assert parse_field("*", 0, 6) == [0, 1, 2, 3, 4, 5, 6]
    assert parse_field("5", 0, 59) == [5]
    assert parse_field("1-3,10", 0, 59) == [1, 2, 3, 10]
    assert parse_field("*/15", 0, 59) == [0, 15, 30, 45]
    assert parse_field("10-20/5", 0, 59) == [10, 15, 20]
    assert parse_field("3,1,3", 1, 12) == [1, 3]
    assert parse_field("*/5", 1, 12) == [1, 6, 11]


@pytest.mark.parametrize("bad", ["", "60", "5-2", "*/0", "a", "1-", "1,,2", "-1", "*/x"])
def test_parse_field_errors(bad):
    with pytest.raises(CronError):
        parse_field(bad, 0, 59)


def test_schedule_errors():
    with pytest.raises(CronError):
        Schedule("* * * *")
    with pytest.raises(CronError):
        Schedule("* * 0 * *")
    with pytest.raises(CronError):
        Schedule("* * * * 7")
    assert issubclass(CronError, ValueError)


def test_matches():
    s = Schedule("30 9 * * 1-5")
    assert s.matches(datetime(2024, 3, 4, 9, 30))       # Monday
    assert not s.matches(datetime(2024, 3, 3, 9, 30))   # Sunday
    assert not s.matches(datetime(2024, 3, 4, 9, 31))
    both = Schedule("0 0 13 * 5")                       # Friday the 13th only
    assert both.matches(datetime(2024, 9, 13, 0, 0))
    assert not both.matches(datetime(2024, 9, 12, 0, 0))
    assert not both.matches(datetime(2024, 8, 13, 0, 0))  # a Tuesday


def test_next_after():
    s = Schedule("*/15 * * * *")
    assert s.next_after(datetime(2024, 1, 1, 10, 7, 42)) == datetime(2024, 1, 1, 10, 15)
    assert s.next_after(datetime(2024, 1, 1, 10, 45)) == datetime(2024, 1, 1, 11, 0)
    assert s.next_after(datetime(2024, 12, 31, 23, 50)) == datetime(2025, 1, 1, 0, 0)
    w = Schedule("30 9 * * 1-5")
    assert w.next_after(datetime(2024, 3, 1, 9, 30)) == datetime(2024, 3, 4, 9, 30)


def test_next_after_rare_and_never():
    assert Schedule("0 12 29 2 *").next_after(datetime(2024, 3, 1)) == datetime(2028, 2, 29, 12, 0)
    assert Schedule("0 0 13 * 5").next_after(datetime(2024, 9, 13, 0, 0)) == datetime(2024, 12, 13, 0, 0)
    assert Schedule("0 0 30 2 *").next_after(datetime(2024, 1, 1)) is None

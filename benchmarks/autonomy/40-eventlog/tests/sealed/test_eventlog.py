import json

import pytest

from eventlog.store import EventLog, CorruptLog
from eventlog.query import query, count_by


def seed(path):
    log = EventLog(path)
    log.append({"ts": 1, "type": "login", "user": "ann"})
    log.append({"ts": 5, "type": "click", "user": "ann", "page": "/"})
    log.append({"ts": 7, "type": "login", "user": "bob"})
    log.append({"ts": 9, "type": "click", "user": "bob", "page": "/a"})
    log.append({"type": "logout", "ts": 12, "user": "ann"})
    return log


def test_append_format_and_read(tmp_path):
    p = tmp_path / "ev.jsonl"
    log = seed(str(p))
    lines = p.read_text().splitlines()
    assert len(lines) == 5
    assert lines[4] == '{"ts": 12, "type": "logout", "user": "ann"}'
    evs = log.read()
    assert [e["ts"] for e in evs] == [1, 5, 7, 9, 12]
    assert evs[1] == {"ts": 5, "type": "click", "user": "ann", "page": "/"}


def test_read_missing_and_blank_lines(tmp_path):
    assert EventLog(str(tmp_path / "none.jsonl")).read() == []
    p = tmp_path / "b.jsonl"
    p.write_text('{"ts": 1, "type": "a"}\n\n   \n{"ts": 2, "type": "b"}\n')
    assert [e["type"] for e in EventLog(str(p)).read()] == ["a", "b"]


def test_append_validation(tmp_path):
    p = tmp_path / "v.jsonl"
    log = EventLog(str(p))
    for bad in [{"type": "x"}, {"ts": "1", "type": "x"}, {"ts": 1}, {"ts": 1, "type": 3}, ["ts", 1]]:
        with pytest.raises(ValueError):
            log.append(bad)
    assert log.read() == []


def test_corrupt(tmp_path):
    p = tmp_path / "c.jsonl"
    p.write_text('{"ts": 1, "type": "a"}\n\n{not json\n')
    with pytest.raises(CorruptLog) as e:
        EventLog(str(p)).read()
    assert e.value.lineno == 3
    p.write_text('[1, 2]\n')
    with pytest.raises(CorruptLog) as e:
        EventLog(str(p)).read()
    assert e.value.lineno == 1
    assert issubclass(CorruptLog, ValueError)


def test_query(tmp_path):
    evs = seed(str(tmp_path / "q.jsonl")).read()
    ts = lambda xs: [e["ts"] for e in xs]
    assert ts(query(evs)) == [1, 5, 7, 9, 12]
    assert ts(query(evs, type="click")) == [5, 9]
    assert ts(query(evs, since=5, until=9)) == [5, 7]
    assert ts(query(evs, where={"user": "ann"})) == [1, 5, 12]
    assert ts(query(evs, type="click", where={"user": "bob", "page": "/a"})) == [9]
    assert query(evs, where={"page": "/zzz"}) == []
    assert ts(query(evs, where={"page": None})) == []


def test_count_by(tmp_path):
    evs = seed(str(tmp_path / "k.jsonl")).read()
    assert count_by(evs, "type") == {"login": 2, "click": 2, "logout": 1}
    assert count_by(evs, "page") == {"/": 1, "/a": 1}
    assert count_by([], "type") == {}

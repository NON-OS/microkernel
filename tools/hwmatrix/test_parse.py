# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify
# it under the terms of the GNU Affero General Public License as published by
# the Free Software Foundation, either version 3 of the License, or
# (at your option) any later version.
#
# This program is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
# GNU Affero General Public License for more details.
#
# You should have received a copy of the GNU Affero General Public License
# along with this program. If not, see <https://www.gnu.org/licenses/>.

"""A record round-trips, and every way to spoil one is refused by name:
each field removed, the value of each field changed, and each rule broken."""

import json
import unittest

from hwmatrix import record
from hwmatrix.parse import Refused, load
from hwmatrix.rows import BASELINE


def booted(status="pass", failures=()):
    return record.build(
        row=BASELINE.name, axis="baseline", config=BASELINE.describe(), commit={"id": "ab" * 20, "clean": True},
        image={"path": "nonos.img", "blake3": "00" * 32}, runner={"cpus": 4, "mem_gb": 15},
        qemu={"version": "QEMU emulator version 8.2.2", "accel": "tcg", "command": "qemu-system-x86_64",
              "tcg_dropped": []},
        decision={"kind": "run", "reason": ""},
        selftest={"outcome": "pass" if status == "pass" else "fail", "exit": 0 if status == "pass" else 1},
        status=status, failures=[{"code": c, "detail": "d"} for c in failures],
        log={"bytes": 3, "blake3": record.digest(b"log"), "file": "logs/x.log.gz"}, seconds=1.0, date="2026-12-03")


def not_run(kind):
    body = {k: v for k, v in booted().items() if k not in ("id", "format")}
    body.update(decision={"kind": kind, "reason": "why"}, selftest={"outcome": "not-run", "exit": None},
                status=kind, failures=[], log=None)
    return record.build(**body)


def refusal(body):
    try:
        load(json.dumps(body))
    except Refused as e:
        return e.name
    return None


def resealed(body, **changes):
    """The record with `changes` and a fresh id, so only the rule can refuse it."""
    out = {k: v for k, v in body.items() if k not in ("id", "format")}
    out.update(changes)
    return record.build(**out)


class Parse(unittest.TestCase):
    def test_round_trip(self):
        for body in (booted(), booted("fail", ("HWM-SELFTEST",)), not_run("needs-kvm"), not_run("runner-limit")):
            self.assertEqual(load(record.dumps(body)), body)

    def test_image_without_the_suite(self):
        lines = {"outcome": "not-in-image", "exit": None, "checker": "the row's expected lines"}
        for body in (resealed(booted(), selftest=lines), resealed(booted("fail", ("HWM-DEVICE",)), selftest=lines)):
            self.assertEqual(load(record.dumps(body)), body)

    def test_every_field_removed(self):
        for name in (*record.FIELDS, "id"):
            body = dict(booted())
            del body[name]
            self.assertIn(refusal(body), ("missing-field", "unknown-format"), name)

    def test_every_field_changed_breaks_the_id(self):
        for name in record.FIELDS[1:]:
            body = dict(booted())
            body[name] = "changed"
            self.assertEqual(refusal(body), "id-mismatch", name)

    def test_rules(self):
        cases = {
            "not-json": "{",
            "not-an-object": "[]",
            "unknown-field": json.dumps({**booted(), "extra": 1}),
            "unknown-status": json.dumps(resealed(booted(), status="maybe")),
            "unknown-failure-code": json.dumps(booted("fail", ("HWM-NOPE",))),
            "status-disagrees-with-failures": json.dumps(resealed(booted(), status="fail")),
            "pass-without-selftest": json.dumps(resealed(booted(), selftest={"outcome": "fail", "exit": 1})),
            "decision-disagrees": json.dumps(resealed(not_run("needs-kvm"), status="runner-limit")),
            "not-run-with-a-boot": json.dumps(resealed(not_run("needs-kvm"), log=booted()["log"])),
            "log-digest-length": json.dumps(resealed(booted(), log={"bytes": 1, "blake3": "ab"})),
            "failure-shape": json.dumps(resealed(booted("fail"), failures=[{"code": "HWM-PANIC"}])),
        }
        for name, text in cases.items():
            with self.assertRaises(Refused, msg=name) as cm:
                load(text)
            self.assertEqual(cm.exception.name, name)


if __name__ == "__main__":
    unittest.main()

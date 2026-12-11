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

"""Reading a result back. The page is generated only from records that pass
every check here; any other is refused with the name of what failed, never
shown with a guess in its place."""

import json

from .judge import CODES
from .record import FIELDS, FORMAT, OUTCOMES, STATUSES, record_id

NOT_RUN = ("needs-kvm", "runner-limit", "missing-tool")


class Refused(ValueError):
    def __init__(self, name, detail=""):
        super().__init__(f"{name}: {detail}" if detail else name)
        self.name = name


def need(cond, name, detail=""):
    if not cond:
        raise Refused(name, detail)


def load(text):
    """The record in `text`, checked; Refused(name) otherwise."""
    try:
        body = json.loads(text)
    except (json.JSONDecodeError, UnicodeDecodeError) as e:
        raise Refused("not-json", str(e)) from e
    need(isinstance(body, dict), "not-an-object")
    need(body.get("format") == FORMAT, "unknown-format", repr(body.get("format")))
    missing = [f for f in (*FIELDS, "id") if f not in body]
    need(not missing, "missing-field", ", ".join(missing))
    extra = sorted(set(body) - {*FIELDS, "id"})
    need(not extra, "unknown-field", ", ".join(extra))
    need(isinstance(body["id"], str) and body["id"] == record_id(body), "id-mismatch")
    check_shape(body)
    return body


def check_shape(body):
    status, failures, selftest = body["status"], body["failures"], body["selftest"]
    need(status in STATUSES, "unknown-status", repr(status))
    need(isinstance(failures, list), "failures-not-list")
    for f in failures:
        need(isinstance(f, dict) and set(f) == {"code", "detail"}, "failure-shape")
        need(f["code"] in CODES, "unknown-failure-code", repr(f["code"]))
    need(isinstance(selftest, dict) and selftest.get("outcome") in OUTCOMES, "selftest-shape")
    decision = body["decision"]
    need(isinstance(decision, dict) and isinstance(decision.get("kind"), str), "decision-shape")
    if status in NOT_RUN:
        need(decision["kind"] == status, "decision-disagrees", f"{decision['kind']} vs {status}")
        need(selftest["outcome"] == "not-run" and body["log"] is None, "not-run-with-a-boot")
        need(not failures, "not-run-with-failures")
        return
    need(decision["kind"] == "run", "decision-disagrees", f"{decision['kind']} vs {status}")
    log = body["log"]
    need(isinstance(log, dict) and isinstance(log.get("blake3"), str), "log-shape")
    need(len(log["blake3"]) == 64, "log-digest-length")
    need((status == "pass") == (not failures), "status-disagrees-with-failures")
    need(status != "pass" or selftest["outcome"] in ("pass", "not-in-image"), "pass-without-selftest")

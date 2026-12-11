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

"""The result of one row, shaped as a receipt: every field that says what ran,
on what, and how it ended, and an id that is the BLAKE3 of all of them, as
abi/receipt_chain.md names a receipt by the hash of its links. It is not an
NRC receipt: an emulator has no TPM of its own to quote it, and the matrix
page says so beside every row."""

import json

from nonos_linux_pack.blake3 import blake3

FORMAT = "nonos.hwmatrix.result/1"
DOMAIN = b"NONOS.hwmatrix.result.v1"
STATUSES = ("pass", "fail", "needs-kvm", "runner-limit", "missing-tool")
# not-in-image: the image of the row carries no attack suite; its own lines judge it.
OUTCOMES = ("pass", "fail", "not-run", "not-in-image")
FIELDS = ("format", "row", "axis", "config", "commit", "image", "qemu", "runner", "decision",
          "selftest", "status", "failures", "log", "seconds", "date")


def canonical(body):
    """The bytes the id covers: sorted keys, no spaces, UTF-8."""
    return json.dumps(body, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode()


def record_id(body):
    return blake3(DOMAIN + canonical({k: body[k] for k in FIELDS})).hex()


def digest(data):
    return blake3(data).hex()


def build(**fields):
    """The record with its id. Every field in FIELDS must be given."""
    missing = [f for f in FIELDS if f not in fields and f != "format"]
    if missing:
        raise ValueError(f"record: missing {', '.join(missing)}")
    body = {"format": FORMAT, **{k: fields[k] for k in FIELDS if k != "format"}}
    body["id"] = record_id(body)
    return body


def dumps(body):
    return json.dumps(body, sort_keys=True, indent=1, ensure_ascii=False) + "\n"

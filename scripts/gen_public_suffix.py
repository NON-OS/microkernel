#!/usr/bin/env python3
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
"""Build the public suffix rules of the browser from the Public Suffix List.
usage: gen_public_suffix.py <public_suffix_list.dat> <version>
The list comes from https://publicsuffix.org/list/public_suffix_list.dat
(Mozilla Public License 2.0). rules.txt holds one rule per line, ASCII and
lower case, both the ICANN and the private sections: an internationalised
label is written in punycode, as the domain of a cookie arrives. SOURCE.txt
records the list version and SHA-256 and its licence."""
import hashlib, sys
from pathlib import Path

OUT = Path("userland/capsule_browser/src/browser/cookie/suffix")
SRC = Path(sys.argv[1])
VERSION = sys.argv[2]


def ascii_label(label):
    if label in ("*",) or label.isascii():
        return label.lower()
    return "xn--" + label.lower().encode("punycode").decode("ascii")


def ascii_rule(rule):
    bang = "!" if rule.startswith("!") else ""
    return bang + ".".join(ascii_label(l) for l in rule.lstrip("!").split("."))


def main():
    raw = SRC.read_bytes()
    rules = []
    for line in raw.decode("utf-8").split("\n"):
        rule = line.split()[0] if line.split() else ""
        if rule and not rule.startswith("//"):
            rules.append(ascii_rule(rule))
    OUT.mkdir(parents=True, exist_ok=True)
    (OUT / "rules.txt").write_text("\n".join(sorted(set(rules))) + "\n")
    (OUT / "SOURCE.txt").write_text(
        "https://publicsuffix.org/list/public_suffix_list.dat\n"
        f"Version: {VERSION} SHA-256: {hashlib.sha256(raw).hexdigest()} Rules: {len(set(rules))}\n"
        "This Source Code Form is subject to the terms of the Mozilla Public\n"
        "License, v. 2.0. If a copy of the MPL was not distributed with this\n"
        "file, You can obtain one at https://mozilla.org/MPL/2.0/.\n")


main()

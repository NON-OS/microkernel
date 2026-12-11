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
"""PV3 content patterns: what in a line of text names the machine or its owner.

Lines are decoded as Latin-1 so the ASCII runs of a binary file match the same
patterns as text. One finding per kind per line, so a line that sets
LANG=en_US.UTF-8 is reported once."""

import re

MAC = re.compile(r"(?<![0-9A-Fa-f:-])[0-9A-Fa-f]{2}([:-])(?:[0-9A-Fa-f]{2}\1){4}[0-9A-Fa-f]{2}(?![0-9A-Fa-f:-])")
NOT_A_MAC = {"00:00:00:00:00:00", "ff:ff:ff:ff:ff:ff"}
MACHINE_ID = re.compile(r"machine[-_]id.{0,40}?(?<![0-9A-Fa-f])([0-9A-Fa-f]{32})(?![0-9A-Fa-f])", re.I)
HOME = re.compile(r"(?<![\w.~-])/(?:home|Users)/([^/\s'\"`,;&]+)/|(?<![\w])[A-Za-z]:\\{1,2}Users\\{1,2}([^\\\s'\"`,;&]+)\\")
# Directories every machine has, and placeholders a document writes instead of a name.
NOT_A_USER = {"shared", "public", "default", "all users", "default user"}
PLACEHOLDER = tuple("$<{*%[(.")
TZ = re.compile(r"(?<![\w.-])(?:Africa|America|Antarctica|Asia|Atlantic|Australia|Europe|Indian|Pacific)"
                r"/[A-Z][A-Za-z_+-]+(?:/[A-Z][A-Za-z_-]+)?(?![\w/])")
LOCALE_NAME = re.compile(r"(?<![\w.-])[a-z]{2,3}_[A-Z]{2}(?:@\w+)?\.(?:UTF-?8|utf-?8|ISO-?8859-\d+|iso8859\d+|GB\w+|EUC-\w+)(?![\w-])")
LOCALE_VAR = re.compile(r"(?<![\w$])(LANG|LANGUAGE|LC_[A-Z]+)=[\"']?([^\s\"';,)]*)")
NEUTRAL_LOCALES = {"", "C", "C.UTF-8", "C.utf8", "C.UTF8", "C.utf-8", "POSIX"}


def mac_text(match):
    return match.group(0).lower().replace("-", ":")


class Patterns:
    """The PV3 content checks, configured by what the run allows."""

    def __init__(self, hostnames=(), allow_macs=(), allow_paths=()):
        self.allow_macs = NOT_A_MAC | {m.lower().replace("-", ":") for m in allow_macs}
        self.allow_paths = tuple(allow_paths)
        names = sorted({h for h in hostnames if h}, key=len, reverse=True)
        self.hosts = (re.compile(r"(?<![\w.-])(?:" + "|".join(re.escape(h) for h in names) + r")(?![\w-])", re.I)
                      if names else None)

    def line(self, text):
        """Yield (kind, matched text) for each identifying thing on one line."""
        for m in MAC.finditer(text):
            if mac_text(m) not in self.allow_macs:
                yield "mac", mac_text(m)
                break
        for m in MACHINE_ID.finditer(text):
            if m.group(1).strip("0"):
                yield "machine-id", m.group(1)
                break
        for m in HOME.finditer(text):
            name = m.group(1) or m.group(2)
            if name.lower() in NOT_A_USER or name.startswith(PLACEHOLDER):
                continue
            if any(m.group(0).replace("\\\\", "\\").startswith(p) for p in self.allow_paths):
                continue
            yield "home-path", m.group(0)
            break
        if "UTC" not in text:
            m = TZ.search(text)
            if m:
                yield "time-zone", m.group(0)
        for kind, found in self._locale(text):
            yield kind, found
            break
        if self.hosts:
            m = self.hosts.search(text)
            if m:
                yield "hostname", m.group(0)

    @staticmethod
    def _locale(text):
        for m in LOCALE_VAR.finditer(text):
            value = m.group(2)
            if value not in NEUTRAL_LOCALES and not value.startswith(("$", "%", "{", "<")):
                yield "locale", m.group(0)
        m = LOCALE_NAME.search(text)
        if m:
            yield "locale", m.group(0)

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

"""The lines of a "NONOS-HWREPORT 1" text, one pattern a kind, as
userland/nonos_hwreport writes them and its parser reads them. A kind not
named here, or a line its pattern does not match to the end, is refused."""

import re

HEADER = "NONOS-HWREPORT 1"
REASONS = ("spawn-refused", "no-device", "init-failed", "timeout", "crashed", "other")

H8 = "[0-9a-f]{8}"
DEC = "(?:0|[1-9][0-9]*)"
WORD = "[A-Za-z0-9._-]{1,40}"

KINDS = {
    "build": rf"build (?P<commit>{WORD}) (?P<profile>{WORD})",
    "posture": r"posture (?:confined|dma-unconfined)",
    "pci": r"pci (?P<id>[0-9a-f]{4}:[0-9a-f]{4}) class=(?P<cls>[0-9a-f]{2}\.[0-9a-f]{2}\.[0-9a-f]{2})"
           r" claimed=[01] external=[01]",
    "acpi": rf"acpi [A-Z0-9_]{{4}} {DEC} {DEC} (?:[0-9a-f]{{64}}|-)",
    "census": rf"census (?:summary {DEC} {DEC} {DEC} {DEC} (?P<verdict>green|red)"
              rf"|[a-z]+ (?:up|absent|missing|held) {DEC} {DEC}(?P<why> [ -~]+)?)",
    "cpu": rf"cpu [0-9a-f]{{24}} (?P<eax>{H8}) l1={H8}\.{H8} l7={H8}\.{H8}\.{H8} x1={H8}\.{H8}",
    # A figure of two significant digits, as bench::round writes it, each
    # name with its own unit, and a run count that fits 32 bits.
    "bench": r"bench (?:(?:mem-read|mem-copy|nvme-seq-read) (?:0|[1-9][0-9]?0*) MB/s"
             r"|tide-wave (?:0|[1-9][0-9]?0*) tok/s) (?P<runs>[1-9][0-9]{0,9})",
    "tpm": rf"tpm {H8} v={H8}\.{H8}\.{H8}\.{H8} type={H8} fw={H8}\.{H8}",
    "driver": r"driver (?P<name>[a-z0-9_.]{1,32}) (?P<id>[0-9a-f]{4}:[0-9a-f]{4})"
              r" (?:(?P<bound>bound)|failed (?P<reason>" + "|".join(REASONS) + "))",
    "image": r"image (?P<digest>[0-9a-f]{64})",
    "log": r"log (?P<text>-|[ -~]{1,235})",
    "end": rf"end (?P<count>{DEC})(?: cut)?",
}
PATTERNS = {k: re.compile(v) for k, v in KINDS.items()}

# What a scrubbed line never holds (userland/nonos_hwreport redact_*.rs): a
# MAC, a UUID, an IPv4 address, a long hex run, a clock time or a date, a
# base64 run (leaks), and a word that puts a line out (PRIVATE). One found
# in a log line or a census reason refuses the report.
LEAK = re.compile(
    r"[0-9a-fA-F]{2}([:-])[0-9a-fA-F]{2}(?:\1[0-9a-fA-F]{2}){4}"
    r"|[0-9a-fA-F]{4}\.[0-9a-fA-F]{4}\.[0-9a-fA-F]{4}"
    r"|[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}"
    r"|\d{1,3}\.\d{1,3}\.\d{1,3}\.\d{1,3}"
    r"|[0-9a-fA-F]{12,}"
    r"|\d{1,2}:\d{2}:\d{2}|\d{4}-\d{2}-\d{2}|\d{1,2}/\d{1,2}/\d{4}|t=\d"
)


def kind_word(line):
    """The kind of a line, for an error message: only a short lower-case
    word is ever shown, so a refusal repeats no text of the report."""
    k = line.split(" ", 1)[0]
    return k if re.fullmatch(r"[a-z]{1,12}", k) else "?"


BASE64 = re.compile(r"[A-Za-z0-9+/]{20,}")
PRIVATE = re.compile(
    r"(?i)(?<![a-z0-9])(?:(?:b?ssid|essid|serial|sn|s/n|uuid|guid|mac|hwaddr|ether|wwn|eui64|nguid"
    r"|imei|iccid|hostname|username|cert|certificate|ek|aik|ekpub|uptime|timezone|tz|locale)"
    r"(?![a-z0-9])|passw|passphrase|/home|psk|-----)")


def leaks(text):
    """A value a scrub masks, found in free text; a base64 run counts when it
    holds a capital and a small letter or a digit, as the scrub reads one."""
    if text in (None, "-"):
        return False
    runs = BASE64.findall(text)
    encoded = any(re.search("[A-Z]", r) and re.search("[a-z0-9]", r) for r in runs)
    return encoded or LEAK.search(text) is not None or PRIVATE.search(text) is not None

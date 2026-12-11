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
"""PV3 on a repository: every commit author and committer must be an allowed
identity, every date must carry +0000 (any other offset names a time zone), and
commit messages get the same content checks as published files."""

import subprocess

GIT_FORMAT = "%x00%H%x1f%an%x1f%ae%x1f%cn%x1f%ce%x1f%ai%x1f%ci%x1f%B"


class Unreadable(Exception):
    """An input that could not be read; the run exits 2."""


def scan_git(repo, patterns, allowed):
    try:
        out = subprocess.run(["git", "-C", repo, "log", "--all", "--format=" + GIT_FORMAT],
                             capture_output=True, check=True).stdout.decode("utf-8", "replace")
    except (OSError, subprocess.CalledProcessError) as e:
        detail = getattr(e, "stderr", b"") or b""
        raise Unreadable(f"git log in {repo}: {detail.decode('utf-8', 'replace').strip() or e}") from e
    findings, commits = [], [c for c in out.split("\0") if c.strip()]
    for c in commits:
        h, an, ae, cn, ce, ad, cd, body = (c.split("\x1f", 7) + [""] * 8)[:8]
        where = f"git:{h[:12]}"
        for role, name, email in (("author", an, ae), ("committer", cn, ce)):
            if (name, email.lower()) not in allowed:
                findings.append((where, f"{role}-identity", f"{name} <{email}>"))
        for role, date in (("author", ad), ("committer", cd)):
            if not date.strip().endswith("+0000"):
                findings.append((where, "time-zone", f"{role} date {date.strip()}"))
        findings += [(f"{where}:{n}", kind, found) for n, line in enumerate(body.splitlines(), 1)
                     for kind, found in patterns.line(line)]
    return findings, len(commits)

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

"""How a Cargo.toml depends on STARKs, read as TOML: every table with a `git`
key, in whatever section and whatever order. `wrong` names each that does not
hold the one pinned commit, and `pinned` writes the commit in."""

import re
import tomllib

URL = "https://github.com/NON-OS/STARKs.git"
PIN_KEYS = ("rev", "branch", "tag")

# Another way to spell the repository: letter case, no .git, ssh.
SPELLED = re.compile(r"github\.com[/:]+NON-OS/STARKs(\.git)?/*$", re.I)

HEADER = re.compile(r"^\s*\[")
PIN = r'(?:rev|branch|tag)\s*=\s*(?:"[^"]*"|\'[^\']*\')'
GIT = re.compile(r'git\s*=\s*(?:"' + re.escape(URL) + r'"|\'' + re.escape(URL) + r"')")


def is_starks(url):
    return isinstance(url, str) and SPELLED.search(url) is not None


def dependencies(table, at=()):
    """(dotted name, table) of every table that names the repository."""
    if isinstance(table, list):
        for i, item in enumerate(table):
            yield from dependencies(item, at + (str(i),))
    if not isinstance(table, dict):
        return
    if is_starks(table.get("git")):
        yield ".".join(at), table
    for key, value in table.items():
        if is_starks(key):
            yield ".".join(at + (key,)), {"git": key, "replaces": True}
        yield from dependencies(value, at + (key,))


def wrong(text, rev):
    """Why each STARKs dependency in `text` does not hold `rev`."""
    try:
        parsed = tomllib.loads(text)
    except tomllib.TOMLDecodeError as e:
        return [f"not TOML: {e}"]
    out = []
    for name, dep in dependencies(parsed):
        if dep.get("replaces"):
            out.append(f"{name}: a section that replaces STARKs")
        elif dep["git"] != URL:
            out.append(f"{name}: git = \"{dep['git']}\", not {URL}")
        elif "branch" in dep or "tag" in dep or dep.get("rev") != rev:
            has = [f'{k} = "{dep[k]}"' for k in PIN_KEYS if k in dep]
            out.append(f"{name}: {', '.join(has) or 'no rev'}")
    return out


def pinned(text, rev):
    """`text` with `rev` in each STARKs dependency, and no branch or tag. What
    this cannot rewrite stays as it is, and `wrong` then names it."""
    lines, table = text.splitlines(keepends=True), []
    for i, line in enumerate(lines):
        if HEADER.match(line):
            table = []
        if line.lstrip().startswith("#") or HEADER.match(line):
            continue
        if GIT.search(line) and "{" in line:
            lines[i] = inline(line, rev)
            continue
        table.append(i)
        if re.match(r"\s*" + GIT.pattern, line):
            section(lines, table, i, rev)
    return "".join(lines)


def inline(line, rev):
    line = re.sub(r"\s*" + PIN + r"\s*,", "", line)
    line = re.sub(r"\s*,\s*" + PIN, "", line)
    line = re.sub(r"\{(?=\S)", "{ ", line)
    return GIT.sub(lambda m: f'{m[0]}, rev = "{rev}"', line, count=1)


def section(lines, before, at, rev):
    """A dependency in a table of its own: the pins of its lines, then the rev."""
    after = range(at + 1, next((j for j in range(at + 1, len(lines)) if HEADER.match(lines[j])), len(lines)))
    for j in [*before, *after]:
        if re.match(r"\s*" + PIN, lines[j]):
            lines[j] = ""
    lines[at] = lines[at].rstrip("\r\n") + f'\nrev = "{rev}"\n'

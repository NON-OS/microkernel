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

"""Where the guest of the copy reaches packages: the relay of the host, or
nothing at all with --offline."""

import re
import sys
import tomllib

from . import paths, tree

# A nonos.toml top-level `KEY = VALUE` line, and the one error the setters raise.
KEY = re.compile(r"^([a-z_]+)\s*=")


class ImageError(RuntimeError):
    pass


def set_keys(text, settings):
    """`text`, a nonos.toml, with each top-level KEY = VALUE line in `settings`
    replaced; an error for a key it does not have before its first table."""
    lines, done = text.splitlines(keepends=True), set()
    for i, line in enumerate(lines):
        if line.startswith("["):
            break
        m = KEY.match(line)
        if m and m.group(1) in settings:
            lines[i] = f"{m.group(1)} = {settings[m.group(1)]}\n"
            done.add(m.group(1))
    missing = set(settings) - done
    if missing:
        raise ImageError(f"nonos.toml has no top-level {', '.join(sorted(missing))}")
    return "".join(lines)


# What --offline blanks in the nonos.toml of the copy: no package mirror and no
# source recipes.
OFFLINE = {"linux_packages": '""', "linux_sources": '""'}


def offline(text):
    """The text of nonos.toml with no package mirror and no source recipes, or
    None if it lacks either key before its first table."""
    try:
        return set_keys(text, OFFLINE)
    except ImageError:
        return None


def go_offline():
    """The copy seals with no package mirror and no source recipes, so it
    builds where neither can be reached. Its Marketplace lists no Linux tool
    and no app built from source (DarkFi, SimpleX); the copy only."""
    toml = paths.TREE / "nonos.toml"
    text = offline(toml.read_text())
    if text is None:
        sys.exit("nonos-dev-image: nonos.toml has no linux_packages or linux_sources line to clear")
    toml.write_text(text)
    tree.commit()


# Where a development guest finds the NONOS package mirror with the mirror
# on: the relay of the host, at the address the user network of QEMU shows the
# host, as its Alpine packages are (docs/build/dev-mirror.md). The relay serves
# the <out>/packages/ of the seal there (nonos-mirror-relay --content), each
# file only as the BLAKE3 its name pins, and the guest holds it to the market pin.
RELAY = "10.0.2.2:8080"


def to_relay(text):
    """The text of nonos.toml with its package mirror the relay of the host;
    the text as it is when it names no mirror, as none is made up; None when
    set_keys finds no top-level line for it."""
    if not tomllib.loads(text).get("linux_packages", ""):
        return text
    try:
        return set_keys(text, {"linux_packages": f'"{RELAY}"'})
    except ImageError:
        return None


def go_relay():
    """The guest of the copy fetches the content of the package mirror from the
    relay of the host: a mirror on the internet is reached only over Tor, which
    a development guest under QEMU may have no way to. The copy only."""
    toml = paths.TREE / "nonos.toml"
    was = toml.read_text()
    text = to_relay(was)
    if text is None:
        sys.exit("nonos-dev-image: nonos.toml's linux_packages is not a line to point at the relay")
    if text != was:
        toml.write_text(text)
        tree.commit()

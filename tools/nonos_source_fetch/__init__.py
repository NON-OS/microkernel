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

"""A pinned source file, from the first place that has it: the NONOS
mirror, then each upstream URL in turn, then the source cache.

    python3 -m nonos_source_fetch OUT SHA256 URL [URL...]

The mirror serves every pinned file by its sha256 at
NONOS_SOURCE_MIRROR/files-<h>/<sha256>, <h> its first hex digit, a site of
its own (docs/market/mirror-pages.md; default http://mirror.nonos.software:80;
empty leaves the mirror out). The cache is NONOS_SRC_CACHE/by-sha256/<sha256>
(default target/src-cache of this tree), which every file fetched from the
network is also written to, so a later build finds it when every host is
down.

A place that cannot be reached, or answers with an error, is passed over
after its tries: the mirror after one, of MIRROR_TIMEOUT seconds at most
between blocks, an upstream host after three. Each place asked is named on
one line of its own, with the address it was asked at and what it answered.
A place that gives bytes other than the pinned ones is refused and nothing
after it is tried: a wrong file is a reason to stop, not to look elsewhere.
When no place has the file, every place is named with what it answered."""

import hashlib
import os
import shutil
import sys
import time
import urllib.error
import urllib.request
from pathlib import Path

MIRROR = "http://mirror.nonos.software:80"
TRIES = 3
# The mirror is asked once, and given this long to connect and to send each
# block: a mirror that is down, or that accepts and then says nothing, costs
# a build seconds before upstream is asked, not minutes.
MIRROR_TIMEOUT = 10
# An upstream host that stops sending for this long is given up on that try.
UPSTREAM_TIMEOUT = 60


class Refused(Exception):
    """A place gave bytes that are not the pinned file."""


def sha256(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for block in iter(lambda: f.read(1 << 20), b""):
            h.update(block)
    return h.hexdigest()


def mirror_base():
    return os.environ.get("NONOS_SOURCE_MIRROR", MIRROR).rstrip("/")


def cache_dir():
    root = Path(__file__).resolve().parents[2]
    return Path(os.environ.get("NONOS_SRC_CACHE") or root / "target" / "src-cache")


def download(url, part, tries=TRIES, delay=None, opener=urllib.request.urlopen, timeout=UPSTREAM_TIMEOUT):
    """`url` into `part`; None when done, else what the last try answered."""
    delay = float(os.environ.get("NONOS_FETCH_DELAY", "10")) if delay is None else delay
    why = "not tried"
    for n in range(tries):
        if n:
            time.sleep(delay)
        try:
            with opener(url, timeout=timeout) as r, open(part, "wb") as f:
                shutil.copyfileobj(r, f)
            return None
        except urllib.error.HTTPError as e:
            why = f"HTTP {e.code}"
        except (urllib.error.URLError, OSError, ValueError) as e:  # a timeout is an OSError
            why = str(getattr(e, "reason", e))
    part.unlink(missing_ok=True)
    return why


def keep(path, want, cache):
    """The fetched `path` in the cache, linked where the file system lets
    it, else copied; a cache that cannot be written loses nothing but that."""
    try:
        entry = cache / "by-sha256" / want
        if not entry.is_file():
            entry.parent.mkdir(parents=True, exist_ok=True)
            tmp = entry.with_name(want + ".part")
            tmp.unlink(missing_ok=True)
            try:
                os.link(path, tmp)
            except OSError:
                shutil.copyfile(path, tmp)
            os.replace(tmp, entry)
    except OSError:
        pass


def places(want, urls, mirror, cache):
    """(name, how) for each place in the order they are tried."""
    out = [("mirror", f"{mirror}/files-{want[:1]}/{want}")] if mirror else []
    out += [("upstream", u) for u in urls]
    out.append(("cache", cache / "by-sha256" / want))
    return out


def say(line):
    print(f"nonos_source_fetch: {line}", file=sys.stderr)


def fetch(out, want, urls, mirror=None, cache=None, tries=TRIES, delay=None,
          opener=urllib.request.urlopen, tell=say):
    """`out` holding the file whose sha256 is `want`; raises Refused for a
    wrong file and SystemExit when no place has it."""
    out = Path(out)
    mirror = mirror_base() if mirror is None else mirror.rstrip("/")
    cache = cache_dir() if cache is None else Path(cache)
    if out.is_file():
        got = sha256(out)
        if got != want:
            raise Refused(f"{out}: sha256 {got}, not the pinned {want}; refused")
        return out
    out.parent.mkdir(parents=True, exist_ok=True)
    part = out.with_name(out.name + ".part")
    said = []
    for name, how in places(want, urls, mirror, cache):
        if name == "cache":
            if not how.is_file():
                said.append(f"cache {how}: absent")
                continue
            tell(f"{out.name} from the cache, as no host gave it")
            shutil.copyfile(how, part)
        else:
            if name == "mirror":
                why = download(how, part, 1, delay, opener, MIRROR_TIMEOUT)
            else:
                why = download(how, part, tries, delay, opener, UPSTREAM_TIMEOUT)
            if why:
                said.append(f"{name} {how}: {why}")
                tell(f"{name} {how}: {why}; trying the next place")
                continue
        got = sha256(part)
        if got != want:
            part.unlink()
            raise Refused(f"{name} {how}: sha256 {got}, not the pinned {want}; refused")
        os.replace(part, out)
        if name != "cache":
            tell(f"{name} {how}: gave {out.name}")
            keep(out, want, cache)
        return out
    raise SystemExit(f"no place gave {out.name} ({want}):\n  " + "\n  ".join(said))


def main(argv=None):
    argv = sys.argv[1:] if argv is None else argv
    if len(argv) < 3:
        print("usage: python3 -m nonos_source_fetch OUT SHA256 URL [URL...]", file=sys.stderr)
        return 2
    try:
        fetch(argv[0], argv[1], argv[2:])
    except Refused as e:
        print(f"nonos_source_fetch: {e}", file=sys.stderr)
        return 1
    except SystemExit as e:
        print(f"nonos_source_fetch: {e}", file=sys.stderr)
        return 1
    return 0

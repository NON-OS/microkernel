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
"""One pinned package, held before anything in it is read: its size, its
sha256 and the sha512 NuGet publishes, over the bytes as fetched into a new
directory of WORK (or as given). Only then is it unpacked, each file made new
(no mode of the package is kept), refusing a link or a name that leaves OUT; a
package of other bytes is refused and a fetched one deleted. A kept OUT is
hashed again, file by file (tree.py, which also unpacks), before it is used."""

import base64
import hashlib
import os
import shutil
import tempfile
import urllib.request

from . import tree

DONE = ".sha256"


def digests(path):
    """(size, sha256 hex, sha512 base64) of the file at PATH."""
    s256, s512, size = hashlib.sha256(), hashlib.sha512(), 0
    with open(path, "rb") as f:
        while chunk := f.read(1 << 20):
            s256.update(chunk)
            s512.update(chunk)
            size += len(chunk)
    return size, s256.hexdigest(), base64.b64encode(s512.digest()).decode("ascii")


def problems(pin, path):
    """What keeps the file at PATH from being the package PIN names."""
    size, s256, s512 = digests(path)
    bad = []
    if size != pin["size"]:
        bad.append(f"size {size}, pinned {pin['size']}")
    if s256 != pin["sha256"]:
        bad.append(f"sha256 {s256}, pinned {pin['sha256']}")
    if s512 != pin["sha512"]:
        bad.append("sha512 not the one NuGet publishes")
    return bad


def fetch(url, dest):
    with urllib.request.urlopen(url, timeout=120) as r, open(dest, "xb") as f:
        shutil.copyfileobj(r, f, 1 << 20)


def fetched(pin, work):
    """(problems, path) of the package of PIN fetched into a new directory
    of WORK; that directory is removed when the fetch fails."""
    os.makedirs(work, exist_ok=True)
    where = tempfile.mkdtemp(dir=work)
    path = os.path.join(where, os.path.basename(pin["url"]))
    try:
        fetch(pin["url"], path)
        return problems(pin, path), path
    except BaseException:
        shutil.rmtree(where)
        raise


def held_package(pin, work, given=None):
    """The path of a package of the pin: GIVEN, or fetched into WORK."""
    bad, path = (problems(pin, given), given) if given else fetched(pin, work)
    if not bad:
        return path
    if not given:
        shutil.rmtree(os.path.dirname(path))
    raise ValueError(f"{path if given else pin['url']}: " + "; ".join(bad))


def package(pin, out, work, given=None, executable=()):
    """OUT unpacked from the held package, each name of EXECUTABLE made
    executable, and kept while OUT.sha256 names the pinned sha256 and the
    files of OUT as unpacked; the path of OUT."""
    done = out.rstrip(os.sep) + DONE
    if os.path.isfile(done) and os.path.isdir(out) and not os.path.islink(out):
        with open(done, encoding="utf-8") as f:
            if f.read() == pin["sha256"] + "\n" + tree.digest(out):
                return out
    if os.path.lexists(out):
        raise ValueError(f"{out}: present and not unpacked from the pinned package")
    path = held_package(pin, work, given)
    tree.unpack(path, out)
    if not given:
        shutil.rmtree(os.path.dirname(path))
    for name in executable:
        os.chmod(os.path.join(out, name), 0o755)
    with open(done, "w", encoding="utf-8") as f:
        f.write(pin["sha256"] + "\n" + tree.digest(out))
    return out

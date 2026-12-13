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
"""The prebuilt SDK of the pin, the one build.sh runs on the build machine:
the zip held to the sha256 of tools/nix/dart-sources.json before anything
in it is read, and unpacked with the mode of each file. The zip is fetched
into a new directory of WORK, or given (the Nix build gives the one it
fetched); a zip of another sha256 is refused and a fetched one deleted."""

import hashlib
import os
import shutil
import stat
import tempfile
import zipfile

from . import fetch, pins as pinlib

DONE = "dart-sdk.sha256"


def sha256_file(path):
    digest = hashlib.sha256()
    with open(path, "rb") as f:
        while chunk := f.read(1 << 20):
            digest.update(chunk)
    return digest.hexdigest()


def held_zip(pins, work, given=None):
    """The path of a zip of the pinned sha256: GIVEN, or fetched into WORK."""
    want = pins["sdk_zip"]["sha256"]
    if given:
        got = sha256_file(given)
        if got != want:
            raise ValueError(f"{given}: sha256 {got}, pinned {want}")
        return given
    os.makedirs(work, exist_ok=True)
    where = tempfile.mkdtemp(dir=work)
    path = os.path.join(where, "dartsdk-linux-x64-release.zip")
    got = fetch.sha256_url(pins["sdk_zip"]["url"], path)
    if got == want:
        return path
    shutil.rmtree(where)
    raise ValueError(f"{pins['sdk_zip']['url']}: sha256 {got}, pinned {want}")


def unpack(path, out):
    """Each file of the zip under OUT with its mode; a link or a name that
    leaves OUT is refused."""
    root = os.path.realpath(out)
    with zipfile.ZipFile(path) as z:
        for info in z.infolist():
            mode = info.external_attr >> 16
            dest = os.path.realpath(os.path.join(root, info.filename))
            if not dest.startswith(root + os.sep):
                raise ValueError(f"{info.filename}: outside the SDK")
            if stat.S_ISLNK(mode):
                raise ValueError(f"{info.filename}: a link in the SDK zip")
            if info.is_dir():
                os.makedirs(dest, exist_ok=True)
                continue
            os.makedirs(os.path.dirname(dest), exist_ok=True)
            with z.open(info) as src, open(dest, "xb") as f:
                shutil.copyfileobj(src, f)
            os.chmod(dest, stat.S_IMODE(mode) or 0o644)


def sdk(pins, out, work, given=None):
    """OUT/dart-sdk unpacked from the held zip, kept when OUT/dart-sdk.sha256
    names the pinned sha256; the path of the dart-sdk directory."""
    want = pins["sdk_zip"]["sha256"]
    home, done = os.path.join(out, "dart-sdk"), os.path.join(out, DONE)
    if os.path.isfile(done):
        with open(done, encoding="ascii") as f:
            if f.read().strip() == want:
                return home
    if os.path.lexists(home):
        raise ValueError(f"{home}: present and not unpacked from the pinned zip")
    zip_ = held_zip(pins, work, given)
    unpack(zip_, out)
    if not given:
        shutil.rmtree(os.path.dirname(zip_))
    if not os.path.isfile(os.path.join(home, "version")):
        raise ValueError(f"{zip_}: no dart-sdk/version in the zip")
    with open(done, "w", encoding="ascii") as f:
        f.write(want + "\n")
    return home


def held(out, work, given=None):
    """(the dart-sdk path, []) or (None, the problem): what `sdk` prints."""
    try:
        return sdk(pinlib.load(), out, work, given), []
    except (OSError, ValueError, zipfile.BadZipFile) as e:
        return None, [f"sdk: {e}"]

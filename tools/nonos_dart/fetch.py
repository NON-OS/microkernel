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
"""Fetches one pinned commit and hashes its tree the way fetchgit and
nix-prefetch-git do (the files of a checkout, .git left out, the NAR hash
in SRI form), and the prebuilt SDK zip with its sha256. Each fetch is
shallow, into a directory of its own, and the caller deletes it."""

import hashlib
import os
import shutil
import subprocess
import urllib.request


def run(*cmd, **kw):
    return subprocess.run(cmd, check=True, capture_output=True, text=True, **kw).stdout.strip()


def tree(url, commit, dest):
    """Fetches COMMIT of URL into the new directory DEST, without .git."""
    os.makedirs(dest)
    run("git", "init", "-q", dest)
    run("git", "-C", dest, "fetch", "-q", "--depth", "1", url, commit)
    run("git", "-C", dest, "-c", "advice.detachedHead=false", "checkout", "-q", commit)
    got = run("git", "-C", dest, "rev-parse", "HEAD")
    if got != commit:
        raise ValueError(f"{url}: fetched {got}, not {commit}")
    shutil.rmtree(os.path.join(dest, ".git"))
    return dest


def nar_hash(path):
    return run("nix", "--extra-experimental-features", "nix-command", "hash", "path", "--type", "sha256",
               "--sri", path)


def sha256_url(url, dest):
    """The sha256 of URL, written to the new file DEST as it streams."""
    digest = hashlib.sha256()
    with urllib.request.urlopen(url, timeout=120) as r, open(dest, "xb") as f:
        while chunk := r.read(1 << 20):
            digest.update(chunk)
            f.write(chunk)
    return digest.hexdigest()

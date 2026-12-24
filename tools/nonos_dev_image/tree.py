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

"""What the copy holds, brought to the checkout, and its commits."""

import os
import shutil
import subprocess
import sys

from . import paths


def tracked():
    """Every file the checkout holds as source, committed or not, ignored ones
    left out, so the copy builds what this tree would. A tracked file deleted in
    the checkout and not yet committed is no longer held, so it is left out too:
    the copy then builds without it, as this tree would."""
    root = paths.ROOT
    out = subprocess.run(["git", "ls-files", "-z", "-co", "--exclude-standard"], cwd=root,
                         capture_output=True, check=True).stdout
    return [p for p in out.decode().split("\0")
            if p and not p.startswith(paths.KEEP_OUT) and os.path.lexists(root / p)]


def sync():
    """Bring the copy to this checkout: changed files copied, gone ones removed.
    The trust set is the own one of the copy once it exists: its throwaway keys
    and the output of the seal live there, and those of the checkout would not
    match them."""
    root, tree = paths.ROOT, paths.TREE
    own_trust = (tree / ".git").is_dir()
    want = set()
    for rel in tracked():
        if own_trust and rel.startswith("nonos-data/trust/"):
            continue
        src, dst = root / rel, tree / rel
        if not src.is_file() and not src.is_symlink():
            continue
        want.add(rel)
        if src.is_symlink():
            if dst.is_symlink() and os.readlink(dst) == os.readlink(src):
                continue
            dst.parent.mkdir(parents=True, exist_ok=True)
            if dst.exists() or dst.is_symlink():
                dst.unlink()
            os.symlink(os.readlink(src), dst)
            continue
        s = src.stat()
        if dst.is_file() and not dst.is_symlink():
            d = dst.stat()
            if d.st_size == s.st_size and int(d.st_mtime) == int(s.st_mtime):
                continue
        dst.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(src, dst)
    if (tree / ".git").is_dir():
        held = paths.sh("git", "ls-files", "-z", capture=True).split("\0")
        for rel in held:
            if rel and rel not in want and not rel.startswith(("nonos-data/", ".keys/")):
                (tree / rel).unlink(missing_ok=True)


def in_copy(names):
    """The names the copy holds. Once the copy has its own trust set, sync
    leaves the trust files of the checkout out, so a trust file new in the
    checkout is named by tracked() and absent here."""
    return [rel for rel in names if os.path.lexists(paths.TREE / rel)]


def commit():
    """The copy is its own repository, so the seal can stage what it writes and
    the flake build it, dated at the release epoch as the kernel names it."""
    root, tree = paths.ROOT, paths.TREE
    git = ["git", "-c", "user.name=nonos-dev", "-c", "user.email=dev@localhost"]
    at = "@" + (root / "tools/nix/source-date-epoch").read_text().strip() + " +0000"
    if not (tree / ".git").is_dir():
        paths.sh("git", "init", "-q")
    paths.sh("git", "add", "-A")
    # What the checkout tracks against its own ignore rules (.cargo/config.toml
    # is one), added by name, so the copy holds exactly the same source. By
    # update-index, which takes each name as it is: git add takes patterns, and
    # matches every one against every file, minutes for the 80,000 here.
    files = "\0".join(in_copy(tracked())).encode()
    r = subprocess.run(["git", "update-index", "--add", "-z", "--stdin"], cwd=tree, input=files)
    if r.returncode != 0:
        sys.exit("nonos-dev-image: git could not add the tracked files")
    if subprocess.run(["git", "diff", "--cached", "--quiet"], cwd=tree).returncode != 0:
        paths.sh(*git, "commit", "-q", "--no-gpg-sign", "-m", "development image source",
                 env={"GIT_AUTHOR_DATE": at, "GIT_COMMITTER_DATE": at})

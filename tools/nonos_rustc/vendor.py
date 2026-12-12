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
"""The crates of ripgrep, vendored offline: `cargo vendor --locked` on the
build machine fetches each crate its Cargo.lock names and checks it against
the checksum there; the vendor directory is then written as one tarball
whose bytes depend on the files alone, held to pins.VENDOR_SHA256. On NONOS
cargo reads that directory and nothing else (CONFIG): no network."""

import gzip
import hashlib
import io
import os
import subprocess
import tarfile
from pathlib import Path

from . import pins

CONFIG = """[source.crates-io]
replace-with = "vendored-sources"

[source.vendored-sources]
directory = "vendor"
"""


def members(root):
    """The files and directories under `root`, sorted, as (name, path); a
    link or anything but a file or directory is refused."""
    out = []
    for p in sorted(Path(root).rglob("*")):
        if p.is_symlink() or not (p.is_file() or p.is_dir()):
            raise SystemExit(f"{p}: not a file or directory, not vendored")
        out.append((p.relative_to(Path(root).parent).as_posix(), p))
    return out


def tarball(root):
    """The gzip tar of `root` and everything under it: names sorted, every
    time 0, owner 0, mode 0644 for a file and 0755 for a directory."""
    raw = io.BytesIO()
    with tarfile.open(fileobj=raw, mode="w", format=tarfile.USTAR_FORMAT) as t:
        top = tarfile.TarInfo(Path(root).name)
        top.type, top.mode = tarfile.DIRTYPE, 0o755
        t.addfile(top)
        for name, p in members(root):
            info = tarfile.TarInfo(name)
            if p.is_dir():
                info.type, info.mode = tarfile.DIRTYPE, 0o755
                t.addfile(info)
                continue
            data = p.read_bytes()
            info.size, info.mode = len(data), 0o644
            t.addfile(info, io.BytesIO(data))
    out = io.BytesIO()
    with gzip.GzipFile(fileobj=out, mode="wb", mtime=0, compresslevel=9) as z:
        z.write(raw.getvalue())
    return out.getvalue()


def unpacked(crate, tarball):
    """The vendor tarball made before (a build without network is given
    it), refused unless its sha256 is the pinned one, unpacked into
    crate/vendor with crate/.cargo/config.toml. Returns the sha256."""
    data = Path(tarball).read_bytes()
    got = hashlib.sha256(data).hexdigest()
    if got != pins.VENDOR_SHA256:
        raise SystemExit(f"{tarball}: sha256 {got}, not the pinned {pins.VENDOR_SHA256}")
    with tarfile.open(fileobj=io.BytesIO(data), mode="r:gz") as t:
        t.extractall(crate, filter="data")
    (Path(crate) / ".cargo").mkdir(exist_ok=True)
    (Path(crate) / ".cargo/config.toml").write_text(CONFIG)
    return got


def vendor(crate, out):
    """Vendor `crate` (holding the kept lock) into crate/vendor, write
    crate/.cargo/config.toml, and the tarball to `out`, refused unless its
    sha256 is the pinned one; when `out` is there already, it is unpacked
    instead (unpacked). Returns the sha256."""
    crate = Path(crate)
    if Path(out).is_file():
        return unpacked(crate, out)
    # The cargo of the pinned nightly: another writes .cargo-checksum.json
    # in another form, and the tarball would not be the pinned one.
    done = subprocess.run(["cargo", "vendor", "--locked", "--versioned-dirs", "vendor"], cwd=crate,
                          env=pins.toolchain_env(os.environ), capture_output=True, text=True)
    if done.returncode:
        raise SystemExit(f"cargo vendor in {crate}: {done.stderr.strip()[-2000:]}")
    (crate / ".cargo").mkdir(exist_ok=True)
    (crate / ".cargo/config.toml").write_text(CONFIG)
    data = tarball(crate / "vendor")
    got = hashlib.sha256(data).hexdigest()
    if got != pins.VENDOR_SHA256:
        raise SystemExit(f"{out}: sha256 {got}, not the pinned {pins.VENDOR_SHA256}")
    Path(out).write_bytes(data)
    return got

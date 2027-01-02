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


"""The Go build cache of the standard library a go image carries at
/usr/lib/go/nonos-std, where the agent links it into the strict box for a
Go test build (userland/tool_agent script.rs GO_STD; without it a test
build writes some 62 MiB of cache, and the /tmp of the box holds 16). It
is built by the go of the image itself, in the tree of its own package:
the cache names the go that built it and the root it built from, so only
that go, at that path, reads it. The packages are those a Go test of the
agent links, as `go list -deps -test` names them for a test of a file,
and the few the planner is told of besides, with the settings of the box
(script.rs GO_BEFORE): no cgo, no vet, a job at a time. It is the build
userland/tool_agent/go_std.sh does on a host.

The go runs in a user namespace of its own, chrooted into the tree: no
root is needed, and nothing of the host is read but /dev/null."""

import os
import re
import shutil
import subprocess
import tarfile
import tempfile
from io import BytesIO
from pathlib import Path

# Where the image carries the cache (script.rs GO_STD, without its /).
PATH = "usr/lib/go/nonos-std"
GO = "/usr/lib/go/bin/go"
# The packages the go of the image runs from: its own and its C library.
NEEDS = ("go", "musl")
# The packages the planner may name beyond those a test links.
BESIDES = ("maps", "math/big", "container/heap", "container/list")
# The settings of the box, as script.rs GO_BEFORE and go_std.sh give them.
ENV = {"GOFLAGS": "-vet=off -p=1", "CGO_ENABLED": "0", "GOTOOLCHAIN": "local", "GOENV": "off",
       "GOTELEMETRY": "off", "GOPROXY": "off", "HOME": "/tmp/w", "GOPATH": "/tmp/w/go",
       "GOCACHE": "/tmp/std", "GOROOT": "/usr/lib/go"}
# A test of a file of module agent, as the box lays one.
MODULE = {"go.mod": "module agent\n\ngo 1.21\n", "a.go": "package agent\n",
          "a_test.go": "package agent\n\nimport \"testing\"\n\nfunc TestA(t *testing.T) {}\n"}
# Less than this is no cache of the library: the host build laid 61 MB.
LEAST = 16 << 20
# A record of the cache: what was built, what came out, its size, the time.
RECORD = re.compile(rb"v1 [0-9a-f]{64} [0-9a-f]{64} [ 0-9]{20} [ 0-9]{20}\n")
# The go of the tree, run in a namespace of its own and chrooted into it.
RUN = 'mount --bind /dev/null "$0/dev/null" && exec chroot "$0" ' + GO + ' "$@"'


def go(root: Path, args: list, run=subprocess.run) -> str:
    """What the go of the tree at `root` printed for `args`; ValueError
    with what it said when it fails."""
    # The host finds unshare, mount and chroot on its own PATH; the go in
    # the tree runs its tools from its own root, by no PATH.
    env = dict(ENV, PATH=os.environ.get("PATH", "/usr/bin:/bin"))
    done = run(["unshare", "-rm", "sh", "-c", RUN, str(root), *args], env=env,
               capture_output=True, text=True, check=False)
    if done.returncode != 0:
        said = (done.stderr or done.stdout or "").strip().splitlines()[-1:] or ["nothing"]
        raise ValueError(f"go {' '.join(args[:3])} failed: {said[0]}")
    return done.stdout


def check(into: Path) -> int:
    """The bytes of the cache laid under `into`; ValueError when there is
    none, or too little to be the library: an image built without it would
    leave each Go goal of the agent ending before any build."""
    cache = into / PATH
    files = [p for p in cache.rglob("*") if p.is_file()] if cache.is_dir() else []
    size = sum(p.stat().st_size for p in files)
    if size < LEAST:
        raise ValueError(f"the go image would carry no prebuilt standard library at /{PATH} "
                         f"({size} bytes in {len(files)} files, at least {LEAST} wanted), and a Go "
                         "test build of the agent does not fit the box without it")
    return size


def steady(cache: Path) -> None:
    """Takes the time of the build out of the cache, so the same go gives
    the same image: each `-a` record ends in the time it was written, 20
    digits wide, which go reads for its age alone, and trim.txt holds the
    time of the last clean-up. ValueError for a record of another form."""
    (cache / "trim.txt").unlink(missing_ok=True)
    for path in cache.glob("*/*-a"):
        record = path.read_bytes()
        if not RECORD.fullmatch(record):
            raise ValueError(f"the Go cache record {path.name} is not of the form known")
        path.write_bytes(record[:-21] + b"1".rjust(20) + b"\n")


def lay(tars: list, into: Path, run=subprocess.run) -> int:
    """Builds the cache with the go of `tars`, the files of the packages in
    NEEDS, and lays it under `into` at PATH; its size in bytes."""
    with tempfile.TemporaryDirectory() as t:
        root = Path(t)
        for body in tars:
            with tarfile.open(fileobj=BytesIO(body)) as tar:
                # The trees of go and of the C library it is linked to:
                # /usr/bin/go is a link by an absolute path, which the filter
                # refuses and the build has no use for.
                own = [m for m in tar.getmembers() if m.name.startswith(("usr/lib/go/", "lib/"))]
                tar.extractall(root, members=own, filter="data")
        return lay_from(root, into, run)


def lay_from(root: Path, into: Path, run=subprocess.run) -> int:
    """`lay`, with the go package already laid in the tree `root`."""
    if not (root / GO.lstrip("/")).is_file():
        raise ValueError(f"the go package holds no {GO}")
    (root / "dev").mkdir(exist_ok=True)
    (root / "dev/null").touch()
    work = root / "tmp/w"
    work.mkdir(parents=True)
    for name, text in MODULE.items():
        (work / name).write_text(text)
    listed = go(root, ["-C", "/tmp/w", "list", "-deps", "-test", "."], run).splitlines()
    # Each package once, by its path: a line may add the test it is built
    # for (`testing [agent.test]`), and the module itself is not the library.
    names = [line.split()[0] for line in listed if line.strip()]
    packages = sorted({n for n in names if not n.startswith("agent")}) + list(BESIDES)
    go(root, ["-C", "/tmp/w", "build", *packages], run)
    (into / PATH).parent.mkdir(parents=True, exist_ok=True)
    shutil.copytree(root / "tmp/std", into / PATH)
    steady(into / PATH)
    return check(into)

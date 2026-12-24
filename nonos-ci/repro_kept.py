#!/usr/bin/env python3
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
"""Each artifact two machines built to different bytes, both copies, and
what diffoscope says between them (.github/workflows/ci-reproducible.yml).

    python3 nonos-ci/repro_kept.py VERDICTS FILES OUT

VERDICTS is the verdicts.json `nonos-verify reproducible` writes: for each
manifest, the one it was held against and the paths whose sha256 differs.
FILES holds MACHINE.tar, each machine's build output. Under OUT, every
differing path gets MACHINE/<path> for both machines and diffoscope.txt,
diffoscope's text report cut to REPORT bytes. A path a tar lacks is said in
missing.txt beside it, so a summary is never silent about what it could not
keep."""
import json
import os
import subprocess
import sys
import tarfile

REPORT = 200_000


def machine(manifest):
    """The machine a manifest path names: manifests/linux-aarch64.json."""
    return os.path.splitext(os.path.basename(manifest))[0]


def pairs(verdicts):
    """(machine, machine it was held against, path) for each difference."""
    for manifest, verdict in sorted(verdicts.items()):
        if isinstance(verdict, dict) and "against" in verdict:
            for path in verdict.get("differs", []):
                yield machine(manifest), machine(verdict["against"]), path


def take(tar_path, path, dest):
    """Copy `path` out of the tar at `tar_path` to `dest`; False when it is
    not there."""
    if not os.path.isfile(tar_path):
        return False
    with tarfile.open(tar_path) as tar:
        for name in (path, "./" + path):
            try:
                member = tar.getmember(name)
            except KeyError:
                continue
            if not member.isfile():
                return False
            os.makedirs(os.path.dirname(dest), exist_ok=True)
            with tar.extractfile(member) as src, open(dest, "wb") as out:
                out.write(src.read())
            return True
    return False


def keep(verdicts, files, out, diffoscope="diffoscope"):
    """Write what the module docstring says; returns the paths kept."""
    kept = []
    for a, b, path in pairs(verdicts):
        here = os.path.join(out, path)
        got = {m: take(os.path.join(files, m + ".tar"), path, os.path.join(here, m, path))
               for m in (a, b)}
        lacking = sorted(m for m, ok in got.items() if not ok)
        if lacking:
            os.makedirs(here, exist_ok=True)
            with open(os.path.join(here, "missing.txt"), "a", encoding="utf-8") as f:
                f.write("".join(f"{m}: no {path} in {m}.tar\n" for m in lacking))
            continue
        report = os.path.join(here, f"diffoscope-{a}-{b}.txt")
        try:
            run = subprocess.run([diffoscope, "--text", "-", "--max-text-report-size",
                                  str(REPORT), os.path.join(here, a, path),
                                  os.path.join(here, b, path)],
                                 capture_output=True, timeout=1200, check=False)
            text = run.stdout[:REPORT] + run.stderr[-4000:]
        except (OSError, subprocess.TimeoutExpired) as e:
            text = f"diffoscope did not run: {e}\n".encode()
        with open(report, "wb") as f:
            f.write(text)
        kept.append(path)
    return kept


def main(argv):
    if len(argv) != 4:
        print(__doc__, file=sys.stderr)
        return 2
    with open(argv[1], encoding="utf-8") as f:
        verdicts = json.load(f)
    kept = keep(verdicts, argv[2], argv[3])
    print("\n".join(f"kept {p}" for p in kept) or "no differing file was kept")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))

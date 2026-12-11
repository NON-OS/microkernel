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

"""The nsh host capsules in the kernel of the copy, and the throwaway records
of the devkit beside it."""

from pathlib import Path

from . import features, paths, tree

# The nsh host capsules, and where the development records of the machine and
# the client files that pair with them are written: outside the copy, since the
# image carries no identity. The machine makes its own host keys at its first
# boot and writes its enrolment request under /nonos/nsh; nsh-devkit, given
# that request, writes the enrolment beside the records.
NSH_FEATURES = ("nonos-capsule-nsh-front", "nonos-capsule-nsh-attest")
NSH_RECORDS = paths.ROOT / "target/dev/nsh-records"
NSH_CLIENT = paths.ROOT / "target/dev/nsh-client"


def devkit_args(request=None, loader=None):
    """The arguments of nsh-devkit: the records of the machine and the client
    files, from keys one run makes afresh, so the two pair; with `request`, the
    directory holding the host.public and enrol.doc of the machine, and
    `loader`, the enrolment for that machine too."""
    out = [str(NSH_RECORDS), str(NSH_CLIENT)]
    if request is None:
        return out
    req = Path(request).resolve()
    return ["enrol", *out, str(req / "host.public"), str(req / "enrol.doc"), loader]


def nsh(on, request=None, loader=None):
    """With `on`, nsh.front and nsh.attest in the kernel of the copy, and the
    throwaway records and client files of the devkit (userland/nsh_server_proofs,
    nsh-devkit) beside the copy, never in it. Nothing is baked into the
    image: the capsules build from committed files alone."""
    if not on:
        return
    root = paths.ROOT
    features.add_features(NSH_FEATURES, "the nsh capsules")
    tree.commit()
    devkit = ["cargo", "run", "-q", "--manifest-path", str(root / "userland/nsh_server_proofs/Cargo.toml"),
              "--bin", "nsh-devkit", "--"]
    paths.sh(*devkit, *devkit_args(request, loader), cwd=root)
    print(f"nonos-dev-image: nsh records in {NSH_RECORDS.relative_to(root)}, "
          f"client files in {NSH_CLIENT.relative_to(root)}")

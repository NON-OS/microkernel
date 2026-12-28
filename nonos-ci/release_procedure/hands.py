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
"""What the owner and the evidence bench do at the steps this host may not do.

The text is the whole of what the procedure says at such a step: who acts,
the command or the place, and what comes back to the run. It names no key,
no host and no ceremony material; the seal and its signature are a manual
ceremony and stay one (docs/roadmap/release-process.md, step 4)."""

VERSION = (
    "owner: set VERSION to the version being cut, in a commit of its own, landed",
    "        through the lane; the procedure reads VERSION and never writes it.",
)
SELFTEST = (
    "bench: make selftest on a booted image built from this commit (S2): the",
    "        capsule, attest and linux lanes; judge the logs with",
    "        nonos-ci/attack_suite_check.py --log <each lane log>.",
)
GATE = (
    "bench: tools/kvm-host/gate.sh <commit> at this commit (REL-8); keep",
    "        summary.txt and every step log it writes, and hand summary.txt back",
    "        with --gate-summary.",
)
SOAK = (
    "bench: 24 hours under load with no crash on the image of this commit",
    "        (REL-7, row SOAK of docs/release/0.9.4-gates-proofs.md).",
)
CUT = (
    "owner: run the cut-release workflow with the version and the commit that",
    "        carries the sealed trust set (.github/workflows/cut-release.yml); it",
    "        tags only a green commit.",
)
SEAL = (
    "owner: seal the release image with the release signer, sign the images and",
    "        their sums, and reseal every capsule preflight names (REL-5, REL-9).",
    "        Land what it wrote under nonos-data/trust, nonos-data/market and",
    "        nonos-data/models in a commit through the lane: the tag carries that",
    "        trust set, and the production build of the tag checks it. Then run",
    "        this procedure again at that commit with --image <the sealed",
    "        nonos.img> --from static.",
)
RUN = (
    "bench: the recorded run of the sealed release image, booted, with its log",
    "        and the image sha256 (REL-6).",
)
PUBLISH = (
    "owner: publish the signed images, the sums, the notes and the table bundle",
    "        of this run (REL-4, REL-5); the procedure never publishes.",
)
ASSETS = (
    "bench: download the assets of the release the workflow published and hand",
    "        their directory back with --assets; release_verify.py checks them.",
)

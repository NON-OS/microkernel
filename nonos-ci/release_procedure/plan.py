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
"""The steps of a release, in the order they happen.

The order follows docs/roadmap/release-process.md: everything that judges
the commit comes before the cut, the seal comes after it, and the checks of
the sealed image come after the seal. Each step names the rows it serves, so
every row of the cut has a step that checks it or a hand that does it."""

from . import checks_bench as bench
from . import checks_changelog as changelog
from . import checks_image as image
from . import checks_rebuilt as rebuilt
from . import checks_rows as rows
from . import checks_tree as tree
from . import hands
from .step import BENCH, CHECK, OWNER, Step

STEPS = (
    Step("tree", "cut", CHECK, "a clean checkout at origin/main", tree.tree),
    Step("version", "REL-3", OWNER, "the version in VERSION", hand=hands.VERSION),
    Step("static", "S3", CHECK, "every static check of the flake passes", tree.static),
    Step("holes", "S4", CHECK, "no sorry in the extraction corpus", tree.proof_holes),
    Step("image", "S1", CHECK, "the image built from this commit", tree.image),
    Step("selftest", "S2, SEC-5", BENCH, "make selftest on a booted image", hand=hands.SELFTEST),
    Step("table", "REL-4", CHECK, "every row of the release table passed", rows.rows),
    Step("ledger", "SEC-6", CHECK, "no open finding at high or critical", rows.ledger),
    Step("triage", "SEC-4", CHECK, "every fuzz crash triaged by the next day", rows.fuzz_triage),
    Step("advisories", "REL-2", CHECK, "every advisory holds against git", rows.advisories),
    Step("preflight", "REL-9", CHECK, "no capsule awaiting the release seal", rows.preflight),
    Step("notes", "REL-3", CHECK, "every commit since the last release has an area", rows.notes),
    Step("changelog", "REL-3", CHECK, "the plain-English changelog of the version", changelog.changelog),
    Step("gate", "REL-8", BENCH, "the full gate at this commit", bench.gate, hands.GATE),
    Step("soak", "REL-7", BENCH, "24 hours under load", hand=hands.SOAK),
    Step("cut", "REL-3", OWNER, "the tag on a green commit", hand=hands.CUT),
    Step("seal", "REL-5, REL-9", OWNER, "the sealed and signed release image", hand=hands.SEAL),
    Step("floor", "REL-5", CHECK, "the rollback floor approval of the image", image.floor),
    Step("sums", "REL-5", CHECK, "the image sums, as a user checks them", image.sums),
    Step("sbom", "SC-3", CHECK, "the bill of materials of the image", image.sbom),
    Step("rebuilt", "SC-4", CHECK, "the artifact tree rebuilt to the same bytes elsewhere", rebuilt.rebuilt),
    Step("run", "REL-6", BENCH, "the recorded run of the release image", hand=hands.RUN),
    Step("assets", "REL-5", BENCH, "the published assets, as a person checks them", bench.assets, hands.ASSETS),
    Step("bundle", "REL-4", CHECK, "the table, notes and sums for the release", image.bundle),
    Step("publish", "REL-4, REL-5", OWNER, "the release made public", hand=hands.PUBLISH),
)


def ids():
    return [s.id for s in STEPS]

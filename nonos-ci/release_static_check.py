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
"""release.yml runs the static release checks and nothing ships past them
(NKA-2026-066): a static job builds the static-tree flake check, and every
job that makes, attests or publishes the release needs it."""

import re
import sys
from pathlib import Path

WORKFLOW = Path(__file__).resolve().parent.parent / '.github/workflows/release.yml'
GATED = ('release-artifacts', 'attestation', 'publish')


def jobs(text: str) -> dict:
    """Each top-level job name and its body, by the layout of the workflow."""
    out, name, body = {}, None, []
    for line in text.splitlines() + ['  end-of-jobs:']:
        m = re.match(r'  ([a-z][a-z0-9_-]*):\s*$', line)
        if m:
            if name:
                out[name] = '\n'.join(body)
            name, body = m.group(1), []
        elif name:
            body.append(line)
    return out


def main(argv: list) -> int:
    text = (Path(argv[1]) if len(argv) > 1 else WORKFLOW).read_text()
    found = jobs(text[text.find('\njobs:'):])
    fails = []
    if '.#checks.x86_64-linux.static-tree' not in found.get('static', ''):
        fails.append('no static job builds the static-tree check')
    for job in GATED:
        m = re.search(r'needs:\s*\[([^\]]*)\]', found.get(job, ''))
        if not m or 'static' not in [n.strip() for n in m.group(1).split(',')]:
            fails.append('%s does not need static' % job)
    for f in fails:
        print('FAIL', f)
    print('release static: %d failure(s)' % len(fails))
    return 1 if fails else 0


if __name__ == '__main__':
    sys.exit(main(sys.argv))

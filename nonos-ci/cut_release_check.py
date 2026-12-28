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
"""cut-release green gate and its tag (NKA-2026-019): no input is
interpolated into a script, every page of check runs is read, a check not
finished is not green, the jobs of this run are left out, and an existing
tag moves only when asked; the tag names the VERSION of the ref, and a commit
no check ran on is not green. The jq filter of the gate is run against
fixture check runs, and the version step and the gate run under bash with
`gh` and `git` answered by fixtures."""

import json
import os
import re
import subprocess
import sys
import tempfile
from pathlib import Path

WORKFLOW = Path(__file__).resolve().parent.parent / '.github/workflows/cut-release.yml'
OWN = '/actions/runs/7/'


def run(name, status, conclusion, url='https://x/actions/runs/1/job/2'):
    return {'name': name, 'status': status, 'conclusion': conclusion, 'details_url': url}


def flagged(filt, runs):
    out = subprocess.run(['jq', '-r', '--arg', 'own', OWN, filt], input=json.dumps({'check_runs': runs}),
                         capture_output=True, text=True, check=True).stdout
    return [l.split(':')[0].strip() for l in out.replace('\\n', '\n').splitlines() if l.strip()]


def ran(body, env, version='0.9.4\n', runs=None):
    """The exit status and output of a step script run by bash in a folder
    holding VERSION, with `git` answering a sha and `gh` the check runs `runs`
    (this run's own job among them when given)."""
    with tempfile.TemporaryDirectory() as d:
        Path(d, 'VERSION').write_text(version)
        bin_ = Path(d, 'bin')
        bin_.mkdir()
        Path(d, 'runs.json').write_text(json.dumps({'check_runs': runs or []}))
        Path(bin_, 'git').write_text('#!/bin/sh\necho 0123abcd\n')
        Path(bin_, 'gh').write_text('#!/bin/sh\ncat "%s"\n' % Path(d, 'runs.json'))
        for f in ('git', 'gh'):
            os.chmod(bin_ / f, 0o755)
        full = dict(os.environ, PATH='%s:%s' % (bin_, os.environ.get('PATH', '')),
                    GITHUB_RUN_ID='7', GITHUB_REPOSITORY='o/r', **env)
        r = subprocess.run(['bash', '-c', body], cwd=d, env=full, capture_output=True, text=True)
        return r.returncode, r.stdout + r.stderr


def steps(text):
    """Each step name and its run script, by the layout of the workflow: a
    step opens at `      - ` and its script is the block under `run: |`."""
    out, name, body, in_run = {}, None, [], False
    for line in text.splitlines() + ['      - end']:
        if line.startswith('      - '):
            if name is not None:
                out[name] = '\n'.join(body)
            m = re.match(r'      - (?:name: )?(.*)', line)
            name, body, in_run = m.group(1).strip() if m else '', [], False
            continue
        if re.match(r'        run: \|', line):
            in_run = True
            continue
        if in_run and (line.startswith('          ') or not line.strip()):
            body.append(line)
        elif in_run:
            in_run = False
    return out


def main():
    scripts = steps(WORKFLOW.read_text())
    fails = []
    for name, body in scripts.items():
        if '${{' in body:
            fails.append('%s interpolates an expression into its script' % name)
    gate = scripts.get("Require the ref's ci to be green", '')
    for need in ('per_page=100&page=${page}', 'page=$((page + 1))', '.status != "completed"', 'contains($own) | not'):
        if need not in gate:
            fails.append('the gate lacks %s' % need)
    tag = scripts.get('Point the tag', '')
    if 'git ls-remote --exit-code --tags origin' not in tag or '"${MOVE}" != "true"' not in tag:
        fails.append('an existing tag moves without being asked')
    m = re.search(r"jq -r --arg own \"\$\{own\}\" '(.*?)' <<<", gate, re.S)
    if not m:
        fails.append('the gate has no jq filter to test')
    else:
        runs = [run('build', 'completed', 'success'), run('lint', 'completed', 'skipped'),
                run('boot', 'in_progress', None), run('kani', 'queued', None),
                run('lean', 'completed', 'failure'), run('tag v1.0.0', 'in_progress', None, 'https://x' + OWN + 'job/9')]
        got = flagged(m.group(1), runs)
        if got != ['boot', 'kani', 'lean']:
            fails.append('the gate flags %s, not boot, kani and lean' % got)
    check = scripts.get('Check the version', '')
    for tag, version, want in (('v0.9.4', '0.9.4\n', 0), ('v0.9.4', ' 0.9.4 \n', 0), ('v0.9.4', '0.9.3.5\n', 1),
                               ('v1.0.0', '0.9.4\n', 1), ('v0.9.4.1', '0.9.4.1\n', 1)):
        rc, out = ran(check, {'VERSION': tag}, version=version)
        if rc != want:
            fails.append('the version step gives %d for the tag %s on VERSION %r, not %d: %s'
                         % (rc, tag, version.strip(), want, out.strip()))
    own = run('tag v0.9.4', 'in_progress', None, 'https://x' + OWN + 'job/9')
    for runs, want in (([], 1), ([own], 1), ([own, run('build', 'completed', 'success')], 0),
                       ([run('build', 'completed', 'failure')], 1)):
        rc, out = ran(gate, {}, runs=runs)
        if rc != want:
            fails.append('the gate gives %d on %s, not %d: %s' % (rc, [r['name'] for r in runs], want, out.strip()))
    rc, out = ran(gate, {}, runs=[own])
    if 'no check ran' not in out:
        fails.append('the gate does not say that no check ran: %s' % out.strip())
    for f in fails:
        print('FAIL', f)
    print('cut-release: %d failure(s)' % len(fails))
    return 1 if fails else 0


if __name__ == '__main__':
    sys.exit(main())

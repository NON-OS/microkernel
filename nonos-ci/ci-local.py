#!/usr/bin/env python3
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Run the CI workflows' jobs on this machine, read from the workflow files.

  nonos-ci/ci-local.py [--list] [--with-installs] [workflow[:job]] ...

With no selection, every job of ci.yml, verify.yml, long.yml, lean.yml and
nox-vyper.yml runs. A job a workflow takes from another file
(`uses: ./.github/workflows/x.yml`) runs from that file with its `with:`
inputs. Each Linux matrix entry runs; macOS and Windows ones are named and
left out. Steps run in order with bash -eo pipefail, the job and step
env and working directory, and GITHUB_ENV, GITHUB_PATH and
GITHUB_STEP_SUMMARY honoured between steps. A step that needs the runner
root never runs; one that installs a tool runs only with --with-installs.
Every skip is printed, so a green local run says what it did not cover.
"""

import os
import subprocess
import sys
import tempfile
import time
from pathlib import Path

import yaml

sys.path.insert(0, str(Path(__file__).resolve().parent))
from ci_local_read import (  # noqa: E402
    Unknown,
    expand,
    head,
    matrix_rows,
    self_test,
    skip_reason,
    took_line,
)

ROOT = Path(__file__).resolve().parent.parent
WF = ROOT / ".github/workflows"
DEFAULT = ["ci", "verify", "long", "lean", "nox-vyper"]


def load(name):
    return yaml.safe_load((WF / f"{name}.yml").read_text())


def jobs(name, inputs, out, via=""):
    """Every runnable (label, job, ctx) of workflow `name`, into `out`."""
    wf = load(name)
    ins = (wf.get("on") or wf.get(True) or {}).get("workflow_call") or {}
    ins = {k: v.get("default") for k, v in (ins.get("inputs") or {}).items()} | inputs
    for jn, job in wf["jobs"].items():
        if "uses" in job:
            jobs(Path(job["uses"]).stem, job.get("with") or {}, out, f"{via}{name}:{jn}>")
            continue
        for row in matrix_rows(job):
            ctx = {"matrix": row, "inputs": ins, "secrets": {}, "env": {}, "steps": {},
                   "github": {"sha": head(), "workspace": str(ROOT), "run_id": "local",
                              "run_attempt": "1", "event": {}, "actor": "local"},
                   "runner": {"temp": "", "os": "Linux"}}
            runs_on = expand(ctx, str(job.get("runs-on", "ubuntu-latest")))
            tag = ",".join(str(v) for v in row.values() if not isinstance(v, dict))
            label = f"{via}{name}:{jn}" + (f"[{tag}]" if tag else "")
            out.append((label, wf, job, ctx, runs_on))


def run_job(label, wf, job, ctx, with_installs):
    ctx["runner"]["temp"] = tempfile.mkdtemp(prefix="ci-local-")
    files = {k: Path(ctx["runner"]["temp"]) / k.lower() for k in
             ("GITHUB_ENV", "GITHUB_PATH", "GITHUB_STEP_SUMMARY", "GITHUB_OUTPUT")}
    for f in files.values():
        f.touch()
    base_dir = ((wf.get("defaults") or {}).get("run") or {}).get("working-directory")
    job_dir = ((job.get("defaults") or {}).get("run") or {}).get("working-directory", base_dir)
    env = os.environ | {k: str(v) for k, v in files.items()} | {"CI": "true"}
    env |= {"RUNNER_TEMP": ctx["runner"]["temp"], "GITHUB_WORKSPACE": str(ROOT)}
    for scope in (wf.get("env") or {}, job.get("env") or {}):
        env |= {k: expand(ctx, str(v)) for k, v in scope.items()}
    for i, step in enumerate(job.get("steps", []), 1):
        name = expand(ctx, step.get("name", f"step {i}"))
        why = skip_reason(step, with_installs)
        if why:
            print(f"ci-local:   skip {name}: {why}")
            continue
        senv = env | {k: expand(ctx, str(v)) for k, v in (step.get("env") or {}).items()}
        for line in files["GITHUB_ENV"].read_text().splitlines():
            if "=" in line:
                k, v = line.split("=", 1)
                senv[k] = v
        extra = files["GITHUB_PATH"].read_text().split()
        senv["PATH"] = ":".join(extra + [senv["PATH"]])
        cwd = ROOT / expand(ctx, step.get("working-directory", job_dir) or ".")
        print(f"ci-local:   run  {name}", flush=True)
        r = subprocess.run(["bash", "--noprofile", "--norc", "-eo", "pipefail", "-c",
                            expand(ctx, step["run"])], cwd=cwd, env=senv)
        if r.returncode != 0:
            return f"{name} exited {r.returncode}"
    return None


def main(argv):
    if "--self-test" in argv:
        return self_test()
    with_installs = "--with-installs" in argv
    picks = [a for a in argv if not a.startswith("--")] or DEFAULT
    found = []
    for p in picks:
        wf_name, _, only = p.partition(":")
        some = []
        jobs(wf_name, {}, some)
        found += [f for f in some if not only or f[0].split("[")[0].endswith(":" + only)]
    failed, times = [], []
    for label, wf, job, ctx, runs_on in found:
        if "--list" in argv:
            print(f"{label}  ({runs_on})")
            continue
        if "ubuntu" not in runs_on and "linux" not in runs_on.lower():
            print(f"ci-local: left out {label}: runs on {runs_on}")
            continue
        print(f"ci-local: job {label}", flush=True)
        start = time.monotonic()
        try:
            why = run_job(label, wf, job, ctx, with_installs)
        except Unknown as e:
            why = f"an expression ci-local does not evaluate: {e}"
        times.append((label, time.monotonic() - start))
        print(f"ci-local: {'FAIL' if why else 'ok  '} {label}" + (f": {why}" if why else ""))
        failed += [label] if why else []
    if times:
        print(took_line(times))
    print(f"ci-local: {len(failed)} job(s) failed" + (": " + " ".join(failed) if failed else ""))
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

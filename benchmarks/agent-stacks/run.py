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
"""The CMP-AGT run of another agent stack: llama-server built from the
llama.cpp commit the tree pins, serving the model the forge asks on the
4 GB class; Goose on each project of a benchmark, from its prompt alone,
in an empty tree; then every tree graded by `forge bench-check`, the
grader the forge's agents face. The logs, the trees, the facts and
summary.md go to OUT.

    bash benchmarks/agent-stacks/fetch_pins.sh PINS
    python3 benchmarks/agent-stacks/run.py --pins PINS [--projects 01-roman-numerals,...]"""

import argparse
import os
import shutil
import subprocess
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

import grade  # noqa: E402
import stack  # noqa: E402

MODEL = "qwen2.5-coder-1.5b-instruct-q4_k_m.gguf"


def build(pins, out, jobs):
    """llama-server and forge, each built once into OUT with at most `jobs`
    jobs at once; what the builds print goes to OUT/build.log, so a failed
    one says why."""
    b = os.path.join(out, "llama-build")
    env = dict(os.environ, CARGO_TARGET_DIR=os.path.join(out, "forge-target"), CARGO_BUILD_JOBS=str(jobs))
    with open(os.path.join(out, "build.log"), "w") as log:
        for argv in (["cmake", "-S", os.path.join(pins, "llama.cpp"), "-B", b, "-DCMAKE_BUILD_TYPE=Release",
                      # No web UI: the agents use the API alone, and the UI is
                      # fetched at build time from outside the pins.
                      "-DLLAMA_CURL=OFF", "-DBUILD_SHARED_LIBS=OFF", "-DLLAMA_BUILD_UI=OFF", "-DLLAMA_USE_PREBUILT_UI=OFF"],
                     ["cmake", "--build", b, "--target", "llama-server", "-j", str(jobs)],
                     ["cargo", "build", "--release", "--locked", "--manifest-path",
                      os.path.join(ROOT, "userland", "agent_forge", "Cargo.toml")]):
            subprocess.run(argv, check=True, stdout=log, stderr=subprocess.STDOUT, env=env)
    return os.path.join(b, "bin", "llama-server"), os.path.join(out, "forge-target", "release", "forge")


def projects(benchmark, only):
    names = sorted(d for d in os.listdir(benchmark) if os.path.isfile(os.path.join(benchmark, d, "PROMPT")))
    return [p for p in names if p in only.split(",")] if only else names


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n", 1)[0])
    ap.add_argument("--pins", required=True)
    ap.add_argument("--benchmark", default=os.path.join(ROOT, "benchmarks", "autonomy"))
    ap.add_argument("--projects", default="", help="comma list; default every project")
    ap.add_argument("--timeout", type=int, default=1800, help="seconds a project may take")
    ap.add_argument("--max-turns", type=int, default=60)
    ap.add_argument("--ctx", type=int, default=16384)
    ap.add_argument("--threads", type=int, default=8, help="build jobs and model server threads, at most")
    ap.add_argument("--out", default=os.path.join(ROOT, "target", "agent-stacks"))
    a = ap.parse_args()
    out, pins = os.path.abspath(a.out), os.path.abspath(a.pins)
    os.makedirs(out, exist_ok=True)
    llama_server, forge = build(pins, out, a.threads)
    goose = os.path.join(pins, "goose")
    chosen = projects(a.benchmark, a.projects)
    trees, seconds, grades = os.path.join(out, "trees"), {}, {}
    with open(os.path.join(out, "server.log"), "w") as slog:
        srv = stack.server(llama_server, os.path.join(pins, MODEL), a.ctx, slog, a.threads)
        try:
            for p in chosen:
                tree, home = os.path.join(trees, p), os.path.join(out, "homes", p)
                for d in (tree, home):
                    shutil.rmtree(d, ignore_errors=True)
                    os.makedirs(d)
                with open(os.path.join(a.benchmark, p, "PROMPT")) as f:
                    prompt = f.read()
                with open(os.path.join(a.benchmark, p, "GRADE")) as f:
                    grades[p] = f.read().strip()
                with open(os.path.join(out, f"{p}.log"), "w") as log:
                    took = stack.run(goose, prompt, tree, home, MODEL, a.timeout, a.max_turns, log)
                seconds[p] = took if took is not None else float(a.timeout)
                print(f"AGT goose {p} {'stopped' if took is None else 'done'} seconds={seconds[p]:.0f}", flush=True)
        finally:
            srv.terminate()
            srv.wait()
    suite = os.path.join(out, "suite")
    grade.layout(a.benchmark, chosen, trees, suite)
    r = subprocess.run([forge, "bench-check", suite, os.path.join(out, "check")], capture_output=True, text=True)
    with open(os.path.join(out, "bench-check.log"), "w") as f:
        f.write(r.stdout + r.stderr)
    passed = grade.verdicts(r.stdout + r.stderr)
    facts = {"date": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
             "commit": subprocess.run(["git", "-C", ROOT, "rev-parse", "HEAD"], capture_output=True,
                                      text=True).stdout.strip(),
             "goose": subprocess.run([goose, "--version"], capture_output=True, text=True).stdout.strip(),
             "model": MODEL, "llama.cpp": "00af63567a3ac073919be039db8492f229de5ffc",
             "timeout s": a.timeout, "max turns": a.max_turns, "context": a.ctx, "threads": a.threads}
    head = "".join(f"- {k}: {v}\n" for k, v in facts.items())
    t = grade.table("goose", grades, passed, seconds)
    with open(os.path.join(out, "summary.md"), "w") as f:
        f.write(f"# CMP-AGT run\n\n{head}\n{t}")
    print(head + "\n" + t)


if __name__ == "__main__":
    main()

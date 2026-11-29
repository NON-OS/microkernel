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

"""The Go standard library's tests for NONOS, which the go_tests
development capsule runs.

  gotests.py build GO OUT [--goos nonos]
      Builds every std package's test binary with GO (the port's toolchain)
      into OUT/bin/<name>.test, zips each package's directory (its files and
      testdata, which `go test` runs the binary in) into OUT/zip/<name>.zip,
      and writes OUT/index.json: one entry per package with its import path,
      name and sizes.

  gotests.py count INDEX
      Prints how many batches the tests make: each at most BATCH_BYTES, what
      one image's store can carry of them.

  gotests.py batch INDEX K/N
      Prints the packages of batch K of the N that count gives, one
      "<path> <name>" line each, as /go_tests/index takes them.

  gotests.py report SERIAL... [--json OUT]
      Reads the serial logs of the go_tests runs and prints the totals, each
      package's verdict and every skip with its reason.
"""

import argparse
import json
import os
import re
import subprocess
import sys
import zipfile


# The kernel spawns a program of at most this many bytes (MAX_ARTIFACT,
# src/syscall/microkernel/capsule_load/copy.rs). A test binary over it is
# linked again without DWARF (-ldflags=-w), which keeps the runtime's own
# tables; one still over it cannot run, and the report says so.
MAX_ARTIFACT = 16 * 1024 * 1024


def name_of(path):
    """The file name a package's files share in the store."""
    return path.replace("/", "-")


def package_dirs(go, goos):
    """Every std package with tests: import path and source directory."""
    env = dict(os.environ, GOOS=goos, GOARCH="amd64", CGO_ENABLED="0", GOTOOLCHAIN="local", GOFLAGS="")
    out = subprocess.run([go, "list", "-e", "-f",
                          "{{if or .TestGoFiles .XTestGoFiles}}{{.ImportPath}} {{.Dir}}{{end}}", "std"],
                         env=env, check=True, capture_output=True, text=True).stdout
    return [tuple(l.split(" ", 1)) for l in out.splitlines() if l.strip()]


# Every member carries this date: the Nix store dates its files 1970, which
# zip cannot hold, and a fixed date keeps the archive the same build to build.
ZIP_DATE = (1980, 1, 1, 0, 0, 0)


def _add(z, path, arcname):
    info = zipfile.ZipInfo(arcname, date_time=ZIP_DATE)
    info.compress_type = zipfile.ZIP_DEFLATED
    info.external_attr = 0o644 << 16
    with open(path, "rb") as f:
        z.writestr(info, f.read())


def zip_package(src, dst):
    """The package's directory as `go test` gives it: the files in it and
    its testdata tree. Other subdirectories are packages of their own."""
    with zipfile.ZipFile(dst, "w") as z:
        for entry in sorted(os.listdir(src)):
            p = os.path.join(src, entry)
            if os.path.isfile(p):
                _add(z, p, entry)
        td = os.path.join(src, "testdata")
        for root, dirs, files in os.walk(td):
            dirs.sort()
            for f in sorted(files):
                p = os.path.join(root, f)
                if os.path.isfile(p):
                    _add(z, p, os.path.relpath(p, src))


def build(args):
    os.makedirs(os.path.join(args.out, "bin"), exist_ok=True)
    os.makedirs(os.path.join(args.out, "zip"), exist_ok=True)
    env = dict(os.environ, GOOS=args.goos, GOARCH="amd64", CGO_ENABLED="0", GOTOOLCHAIN="local", GOFLAGS="")
    index, failed, omitted = [], [], []
    for path, src in package_dirs(args.go, args.goos):
        name = name_of(path)
        binary = os.path.join(args.out, "bin", name + ".test")
        r = subprocess.run([args.go, "test", "-c", "-o", binary, path], env=env, capture_output=True, text=True)
        if r.returncode != 0 or not os.path.isfile(binary):
            failed.append((path, (r.stderr or r.stdout).strip()))
            continue
        dwarf = True
        if os.path.getsize(binary) > MAX_ARTIFACT:
            dwarf = False
            r = subprocess.run([args.go, "test", "-c", "-ldflags=-w", "-o", binary, path],
                               env=env, capture_output=True, text=True)
            if r.returncode != 0:
                failed.append((path, (r.stderr or r.stdout).strip()))
                continue
        if os.path.getsize(binary) > MAX_ARTIFACT:
            omitted.append({"path": path, "reason": "test binary is %d bytes without DWARF, over the "
                            "kernel's %d-byte spawn limit" % (os.path.getsize(binary), MAX_ARTIFACT)})
            os.remove(binary)
            continue
        z = os.path.join(args.out, "zip", name + ".zip")
        zip_package(src, z)
        index.append({"path": path, "name": name, "bin_bytes": os.path.getsize(binary),
                      "zip_bytes": os.path.getsize(z), "dwarf": dwarf})
    with open(os.path.join(args.out, "index.json"), "w") as f:
        json.dump(index, f, indent=1)
    with open(os.path.join(args.out, "omitted.json"), "w") as f:
        json.dump(omitted, f, indent=1)
    for path, err in failed:
        print(f"gotests.py: {path}: the test binary did not build:\n{err}", file=sys.stderr)
    print(f"gotests.py: {len(index)} test binaries ({sum(not e['dwarf'] for e in index)} without DWARF), "
          f"{len(omitted)} over the spawn limit, {len(failed)} that did not build")
    return 1 if failed else 0


# What one image's store may carry of the tests: the file service loads
# at most 96 MiB of store (MAX_PAYLOAD, tools/nonos-store-pack), and the
# rest of a development store, its capsules and demo files, takes about
# 16 MiB of it.
BATCH_BYTES = 76 * 1024 * 1024


def size(e):
    return e["bin_bytes"] + e["zip_bytes"]


def batches(index, cap=BATCH_BYTES):
    """The packages packed into batches of at most cap bytes, first fit
    by size, largest first; each batch in import path order. A package
    larger than cap alone is an error."""
    out, load = [], []
    for e in sorted(index, key=lambda e: (-size(e), e["path"])):
        if size(e) > cap:
            sys.exit(f"gotests.py: {e['path']} is {size(e)} bytes, more than a batch holds ({cap})")
        for i in range(len(out)):
            if load[i] + size(e) <= cap:
                out[i].append(e)
                load[i] += size(e)
                break
        else:
            out.append([e])
            load.append(size(e))
    return [sorted(b, key=lambda e: e["path"]) for b in out]


def parse_batch(spec):
    m = re.fullmatch(r"(\d+)/(\d+)", spec)
    if not m or not 1 <= int(m.group(1)) <= int(m.group(2)):
        sys.exit(f"gotests.py: batch {spec!r} is not K/N with 1 <= K <= N")
    return int(m.group(1)), int(m.group(2))


def batch(args):
    k, n = parse_batch(args.spec)
    with open(args.index) as f:
        index = json.load(f)
    all_batches = batches(index)
    if n != len(all_batches):
        sys.exit(f"gotests.py: the tests make {len(all_batches)} batches, not {n}")
    for e in all_batches[k - 1]:
        print(e["path"], e["name"])
    return 0


def count(args):
    with open(args.index) as f:
        print(len(batches(json.load(f))))
    return 0


RECORD = re.compile(r"GOTEST(-START|-END|-OUT|-DONE|-STORE)? (.*)")


def report(args):
    pkgs = {}   # path -> {"status", "exit", "secs", "pass", "fail", "skip": [(test, reason)]}
    done = []
    for log in args.serial:
        with open(log, "rb") as f:
            text = f.read().decode("utf-8", "replace")
        for line in text.splitlines():
            i = line.find("GOTEST")
            if i < 0:
                continue
            m = RECORD.match(line[i:])
            if not m:
                continue
            kind, rest = m.group(1) or "", m.group(2)
            if kind == "-DONE":
                done.append(rest)
                continue
            if kind == "-STORE":
                continue
            parts = rest.split(" ", 3)
            p = pkgs.setdefault(parts[0], {"status": "unfinished", "exit": None, "secs": None,
                                           "pass": 0, "fail": [], "skip": []})
            if kind == "-END" and len(parts) >= 2:
                p["status"] = parts[1]
                for kv in parts[2:]:
                    for field in kv.split():
                        if field.startswith("exit="):
                            p["exit"] = int(field[5:])
                        elif field.startswith("secs="):
                            p["secs"] = int(field[5:])
            elif kind == "" and len(parts) >= 3:
                verdict, test = parts[1], parts[2]
                if verdict == "PASS":
                    p["pass"] += 1
                elif verdict == "FAIL":
                    p["fail"].append(test)
                elif verdict == "SKIP":
                    p["skip"].append((test, parts[3] if len(parts) > 3 else ""))
    totals = {"packages": len(pkgs), "ok": 0, "FAIL": 0, "timeout": 0, "crash": 0, "unfinished": 0,
              "tests_pass": 0, "tests_fail": 0, "tests_skip": 0}
    for p in pkgs.values():
        totals[p["status"]] = totals.get(p["status"], 0) + 1
        totals["tests_pass"] += p["pass"]
        totals["tests_fail"] += len(p["fail"])
        totals["tests_skip"] += len(p["skip"])
    print("packages: {packages} (ok {ok}, FAIL {FAIL}, timeout {timeout}, crash {crash}, unfinished {unfinished})"
          .format(**totals))
    print("tests: {tests_pass} passed, {tests_fail} failed, {tests_skip} skipped".format(**totals))
    print("runs completed: %d" % len(done))
    if args.omitted:
        with open(args.omitted) as f:
            for o in json.load(f):
                print(f"not run    {o['path']}: {o['reason']}")
    for path in sorted(pkgs):
        p = pkgs[path]
        print(f"\n{p['status']:10} {path}  pass={p['pass']} fail={len(p['fail'])} skip={len(p['skip'])}"
              f" exit={p['exit']} secs={p['secs']}")
        for t in p["fail"]:
            print(f"    FAIL {t}")
        for t, why in p["skip"]:
            print(f"    SKIP {t}: {why}")
    if args.json:
        with open(args.json, "w") as f:
            json.dump({"totals": totals, "packages": pkgs}, f, indent=1)
    return 0


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)
    b = sub.add_parser("build")
    b.add_argument("go")
    b.add_argument("out")
    b.add_argument("--goos", default="nonos")
    b.set_defaults(fn=build)
    c = sub.add_parser("count")
    c.add_argument("index")
    c.set_defaults(fn=count)
    s = sub.add_parser("batch")
    s.add_argument("index")
    s.add_argument("spec")
    s.set_defaults(fn=batch)
    r = sub.add_parser("report")
    r.add_argument("serial", nargs="+")
    r.add_argument("--json")
    r.add_argument("--omitted", help="the build's omitted.json: packages whose test binary cannot run")
    r.set_defaults(fn=report)
    args = ap.parse_args()
    sys.exit(args.fn(args))


if __name__ == "__main__":
    main()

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

"""One row, end to end: decide, boot, check, record."""

import datetime
import gzip
import os
import subprocess
import sys
import time

from . import arch, facts, feasible, judge, launch, record, tcg, watch

CHECKER = "nonos-ci/attack_suite_check.py"
SATA_BYTES = 64 << 20
# The launcher stops QEMU at its own timeout; this is for a launcher that hangs.
GRACE = 120


def selftest(root, log, out):
    argv = [sys.executable, CHECKER, "--log", log, "--boot", "capsule", "--json", out]
    proc = subprocess.run(argv, cwd=root, capture_output=True, text=True)
    return proc.returncode


def boot(row, ctx, scratch):
    """(launcher rc, launcher output, qemu line, seconds, serial log path)."""
    sata = os.path.join(scratch, f"{row.name}.sata.img")
    on_disk = feasible.backing(row, ctx.runner) == feasible.FILE
    ram = os.path.join(scratch, f"{row.name}.ram") if on_disk else None
    if row.sata:
        with open(sata, "wb") as f:
            f.truncate(SATA_BYTES)
    serial = os.path.join(scratch, f"{row.name}.log")
    if os.path.exists(serial):
        os.unlink(serial)
    argv = launch.argv(row, ctx.images[row.image], serial, ctx.timeout, sys.executable)
    started = time.monotonic()
    try:
        rc, out = watch.run(argv, ctx.root, launch.environment(row, sata, ram_file=ram), serial,
                            ctx.timeout + GRACE)
    finally:
        for path in (sata, ram):
            if path and os.path.exists(path):
                os.unlink(path)
    return rc, out, launch.qemu_line(out), time.monotonic() - started, serial


def boot_arch(row, ctx):
    """An aarch64 or riscv64 row: its boot check, run to its own end."""
    serial = os.path.join(ctx.scratch, f"{row.name}.log")
    if os.path.exists(serial):
        os.unlink(serial)
    argv = arch.argv(row, ctx.images[row.image], serial, ctx.timeout, sys.executable)
    started = time.monotonic()
    try:
        proc = subprocess.run(argv, cwd=ctx.root, capture_output=True, text=True, timeout=ctx.timeout + GRACE)
        rc, out = proc.returncode, proc.stdout + proc.stderr
    except subprocess.TimeoutExpired:
        rc, out = -1, f"the boot check hung past {ctx.timeout + GRACE}s"
    return rc, out, " ".join(argv[1:]), time.monotonic() - started, serial


def arch_record(row, ctx, base, qemu):
    rc, out, line, seconds, serial = boot_arch(row, ctx)
    log = open(serial, "rb").read() if os.path.exists(serial) else b""
    status, failures = judge.judge_arch(rc, out, log.decode(errors="replace"), row.expect)
    qemu.update(command=line, tcg_dropped=[], version=facts.qemu_version(facts.EMULATORS[row.arch]))
    logname = f"logs/{row.name}.log.gz"
    rec = record.build(**base, qemu=qemu,
                       selftest={"outcome": "pass" if rc == 0 else "fail", "exit": rc,
                                 "checker": arch.checker(row)},
                       status=status, failures=[{"code": c, "detail": d} for c, d in failures],
                       log={"bytes": len(log), "blake3": record.digest(log), "file": logname},
                       seconds=round(seconds, 1))
    return rec, (logname, log)


def row_record(row, ctx):
    kind, reason = feasible.decide(row, ctx.runner)
    image = ctx.image_facts.get(row.image, {"name": row.image})
    base = dict(row=row.name, axis=row.axis, config=row.describe(), commit=ctx.commit,
                image=image, runner=ctx.host, decision={"kind": kind, "reason": reason},
                date=datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds"))
    qemu = {"version": ctx.qemu_version, "accel": "kvm" if ctx.runner.kvm else "tcg",
            "memory": feasible.backing(row, ctx.runner) or "none"}
    if kind != feasible.RUN:
        qemu.update(command="", tcg_dropped=list(ctx.runner.dropped.get(row.cpu, ())))
        return record.build(**base, qemu=qemu, selftest={"outcome": "not-run", "exit": None},
                            status=kind, failures=[], log=None, seconds=0.0), None
    if row.arch != "x86_64":
        return arch_record(row, ctx, base, qemu)
    rc, out, line, seconds, serial = boot(row, ctx, ctx.scratch)
    log = open(serial, "rb").read() if os.path.exists(serial) else b""
    text = log.decode(errors="replace")
    # A row whose image has no attack suite is judged on its own lines alone.
    if row.attack:
        checker = selftest(ctx.root, serial, serial + ".selftest.json") if log else 2
        suite = {"outcome": "pass" if checker == 0 else "fail", "exit": checker, "checker": f"{CHECKER} --boot capsule"}
    else:
        checker = 0 if log else 2
        suite = {"outcome": "not-in-image", "exit": None, "checker": "the row's expected lines"}
    status, failures = judge.judge(rc, out, text, checker, row.expect, row.spawn)
    qemu.update(command=line, tcg_dropped=[] if ctx.runner.kvm else list(tcg.dropped(out)))
    logname = f"logs/{row.name}.log.gz"
    rec = record.build(**base, qemu=qemu,
                       selftest=suite,
                       status=status, failures=[{"code": c, "detail": d} for c, d in failures],
                       log={"bytes": len(log), "blake3": record.digest(log), "file": logname},
                       seconds=round(seconds, 1))
    return rec, (logname, log)


def write(out_dir, rec, log):
    os.makedirs(os.path.join(out_dir, "logs"), exist_ok=True)
    with open(os.path.join(out_dir, f"{rec['row']}.json"), "w") as f:
        f.write(record.dumps(rec))
    if log:
        name, data = log
        # mtime 0, so the same log compresses to the same bytes.
        with gzip.GzipFile(os.path.join(out_dir, name), "wb", mtime=0) as f:
            f.write(data)

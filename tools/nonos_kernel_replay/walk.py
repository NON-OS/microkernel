# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Every case, each after its control, one record per case.

boot(name, fresh) runs one boot and gives its serial log: fresh, a new
machine from the image under test; not fresh, the machine of the last boot
kept. place(data) swaps kernel.bin on the kept system partition. A case whose
kernel cannot be made or was not given, or whose control did not boot, is
recorded with why and never booted: a refusal after a control that failed
shows nothing."""

import hashlib
import json

from . import footer, judge


def kernel(c, base, given):
    """(kernel, None) for case `c`, or (None, why it cannot run)."""
    try:
        if c.given is None:
            return footer.made(c.name, base), None
        if given.get(c.given) is None:
            return None, f"no --{c.given} image given: this case needs a kernel built and sealed elsewhere"
        return footer.given(c.name, given[c.given], base), None
    except footer.FooterError as e:
        return None, str(e)


def walk(cases, base, given, boot, place, results):
    """Run `cases` against the signed kernel `base`; write each record to the
    open file `results` and return them all."""
    done = []

    def record(c, status, why, data=None, control=None):
        rec = {"case": c.name, "refused_by": c.refused, "what": c.what, "status": status, "why": why,
               "control": control, "kernel_sha256": hashlib.sha256(data).hexdigest() if data else None}
        results.write(json.dumps(rec, sort_keys=True) + "\n")
        results.flush()
        done.append(rec)

    for c in cases:
        data, why = kernel(c, base, given)
        if data is None:
            record(c, "blocked" if c.given and why.startswith("no --") else "error", why)
            continue
        ok, said = judge.control(boot(f"{c.name}-control", True))
        if not ok:
            record(c, "error", f"the control did not boot: {said}", data, said)
            continue
        place(data)
        ok, why = judge.case(c, boot(c.name, False))
        record(c, "refused" if ok else "not-refused", why, data, said)
    return done


def summary(records, cases):
    """Counts by status, and whether every case of `cases` was refused."""
    counts = {}
    for r in records:
        counts[r["status"]] = counts.get(r["status"], 0) + 1
    ran = [r["case"] for r in records]
    ok = bool(records) and sorted(ran) == sorted(c.name for c in cases) and all(r["status"] == "refused" for r in records)
    return counts, ok

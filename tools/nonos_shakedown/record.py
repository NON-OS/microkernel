# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The record of a run: what was booted, where, and what each test came to."""

import json
import time

from nonos_records import host


def about(root, image):
    """The checkout, the image by its digest, and the host the tests ran on."""
    return {"date": time.strftime("%Y-%m-%d", time.gmtime()), "commit": host.commit(root),
            "image_sha256": host.sha256(image), "accelerator": host.accel(), "cpu": host.cpu_model()}


def passed(results):
    """No test failed, and one at least passed: a run of skips proves nothing."""
    states = [r["state"] for r in results]
    return "FAIL" not in states and "pass" in states


def count(results):
    n = {s: sum(r["state"] == s for r in results) for s in ("pass", "FAIL", "skipped")}
    return f"{n['pass']} passed, {n['FAIL']} failed, {n['skipped']} skipped"


def page(about, results):
    """The record as a page: the machine, the table, then the pictures."""
    out = [f"# Shakedown, {about['date']}", "", f"{count(results)}.", "",
           "| Item | Value |", "|---|---|",
           f"| Commit of the checkout | `{about['commit']}` |",
           f"| Image, sha256 | `{about['image_sha256']}` |",
           f"| Processor of the host | {about['cpu']}, `{about['accelerator']}` |", "",
           "| Test | Result | Time | What it shows |", "|---|---|---:|---|"]
    for r in results:
        state = r["state"] + (f": {r['why']}" if r["why"] else "")
        name = f"[{r['name']}]({r['name']}/serial.txt)" if r["state"] != "skipped" else r["name"]
        out.append(f"| {name} | {state.replace('|', '/')} | {r['seconds']} s | {r['shows']} |")
    for r in results:
        if r["pictures"]:
            out += ["", f"## {r['name']}", ""]
            out += [f"![{r['name']}, {p[:-4]}]({r['name']}/{p})" for p in r["pictures"]]
    return "\n".join(out) + "\n"


def write(out, about, results):
    (out / "README.md").write_text(page(about, results), encoding="utf-8")
    (out / "results.json").write_text(json.dumps({**about, "tests": results}, indent=1) + "\n", encoding="utf-8")

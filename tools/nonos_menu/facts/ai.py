# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The AI of the image: Tide and what goes with it, and the models it runs.
No image carries a model: Tide downloads one, or it lies on a drive beside."""

import re

from . import Page, Row
from .parts import listed, part

GB = 10 ** 9
KEEP = 1 << 30          # what setup leaves the system (capsule_setup_wizard/src/qwen/fit.rs)
RUN = 1 << 29           # and what a model takes beside its file and a fifth of it


def named(tier):
    """qwen3-30b-a3b as Qwen3 30B, vl-2b as Qwen3 VL 2B."""
    m = re.match(r"(?:qwen([\d.]+)-)?(?:(vl|coder)-)?([\d.]+b)(?:-a\d+b)?\Z", tier)
    if m:
        series = m.group(1) or {"vl": "3", "coder": "2.5"}.get(m.group(2), "")
        kind = {"vl": " with pictures", "coder": " for code"}.get(m.group(2), "")
        return f"Qwen{series} {m.group(3).upper()}{kind}"
    size = {"small": "0.5B", "medium": "1.5B", "large": "3B", "xlarge": "7B", "xxl": "14B", "max": "32B"}.get(tier)
    return f"Qwen2.5 {size}" if size else tier


def memory(size):
    """The whole GB of memory a model of `size` bytes needs."""
    return -(-(size + size // 5 + RUN + KEEP) // (1 << 30))


def table():
    """[(tier, bytes, [(file, bytes, sha256)])], the smallest first."""
    from nonos_qwen_tier.pins import pins
    return sorted(((t, sum(n for _, n, _ in files), files) for t, files in pins().items()), key=lambda m: m[1])


def rows(app):
    from .tryit import row
    page = listed(app, "AI", app.cat.group("ai"))
    page.rows.sort(key=lambda r: r.key != "tide")
    if "net-anon" in app.cat.metas:
        page.rows.append(part(app, "net-anon"))
    found = table()
    page.rows += [Row("models", "Models", f"{len(found)}", "Sizes and the memory each one needs", "plain", ("open", "models")),
                  Row("route", "Where a model comes from", "Tor", "Downloaded through Tor, then checked", "plain", (),
                      "The program that downloads models has only the Tor route. Each file is checked against the sum in this tree before it runs."),
                  row(app, "models")]
    return page


def models(app):
    out = []
    for tier, size, files in table():
        sums = [f"{name}  {n:,} bytes  sha256 {sha}" for name, n, sha in files]
        out.append(Row(tier, named(tier), f"{size / GB:.1f} GB", f"Needs {memory(size)} GB of memory", "plain",
                       ("words", named(tier), *sums), "Tide downloads it when you ask for it. An image never carries a model."))
    return Page("Models", out)

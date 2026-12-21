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
"""The pages CMP-BRW loads, generated from a fixed seed so every browser
and every machine gets the same bytes, one page per kind of work a
browser is slow at: a long text that wraps, a CSS grid of many cells, a
table of many rows, and an inline SVG of many shapes. Each ends with a
script that, once the page has loaded, reports to the page server the
browser's own Navigation Timing load end and its first contentful paint,
so no automation framework sits between the browser and the figure. The
paint entry can come after the load event, so the script waits for it up
to 2 s and reports -1, no paint seen, after that."""

import random

REPORT = """<script>
addEventListener("load", () => {
  const n = performance.getEntriesByType("navigation")[0];
  let sent = false;
  const send = (fcp) => {
    if (sent) return;
    sent = true;
    fetch("/report?page=%s&load=" + (n ? n.loadEventStart : -1) + "&fcp=" + fcp);
  };
  try {
    new PerformanceObserver((l) => {
      const e = l.getEntriesByName("first-contentful-paint")[0];
      if (e) send(e.startTime);
    }).observe({type: "paint", buffered: true});
  } catch (e) {}
  setTimeout(() => send(-1), 2000);
});
</script>"""

WORDS = ("kernel capability endpoint notification frame page table grant badge "
         "reply receive signal wait thread process scheduler core").split()


def _text(r):
    paras = (" ".join(r.choice(WORDS) for _ in range(120)) for _ in range(400))
    return "".join(f"<p>{p}</p>" for p in paras)


def _grid(r):
    cells = "".join(f'<div style="background:#{r.randrange(1 << 24):06x}">{i}</div>' for i in range(3000))
    return f'<div style="display:grid;grid-template-columns:repeat(30,1fr);gap:2px">{cells}</div>'


def _table(r):
    rows = "".join(f"<tr><td>{i}</td><td>{r.choice(WORDS)}</td><td>{r.random():.6f}</td></tr>" for i in range(2000))
    return f"<table border=1><tr><th>n</th><th>word</th><th>value</th></tr>{rows}</table>"


def _svg(r):
    shapes = "".join(f'<circle cx="{r.randrange(1000)}" cy="{r.randrange(700)}" r="{r.randrange(2, 30)}" '
                     f'fill="#{r.randrange(1 << 24):06x}"/>' for _ in range(4000))
    return f'<svg width="1000" height="700" xmlns="http://www.w3.org/2000/svg">{shapes}</svg>'


PAGES = {"text": _text, "grid": _grid, "table": _table, "svg": _svg}


def page(name):
    """The bytes of page `name`; KeyError for a page that is not one."""
    body = PAGES[name](random.Random(f"cmp-brw-{name}"))
    return (f"<!doctype html><html><head><meta charset=utf-8><title>{name}</title></head>"
            f"<body>{body}{REPORT % name}</body></html>").encode()

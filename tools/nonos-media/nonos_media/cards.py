# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""A title card or plate as frames an edit can cut: its entrance drawn
frame by frame until every part has settled, then held by the edit
(tpad), so a five second plate costs about a second of drawing. Frames go
to a folder named by the hash of everything that draws them (the card,
the raster, the rate, the style and the brand sources), so a rebuild
reuses them and a changed token draws them again."""

import hashlib
import json
from pathlib import Path

from . import plate, title
from .brand import SPEC, load

STYLES = {"plate": plate.render, "card": title.render}


def settle_ms(brand):
    """When the last of four parts has settled: three steps, then one
    confirmation."""
    return 3 * brand.motion["STEP_MS"] + brand.motion["CONFIRM_MS"]


def key(spec, size, fps, style):
    h = hashlib.sha256(json.dumps([spec, size, fps, style], sort_keys=True, ensure_ascii=False).encode())
    for f in sorted(SPEC.glob("*.rs")):
        h.update(f.read_bytes())
    h.update(Path(plate.__file__).read_bytes())
    h.update(Path(title.__file__).read_bytes())
    return h.hexdigest()[:20]


def frames(spec, size, fps, cache, style="plate", animate=True):
    """The folder of the card frames (000000.png on), and how many."""
    brand = load()
    out = Path(cache) / key(spec, list(size), fps, style)
    done = out / "done"
    if done.exists():
        return out, int(done.read_text())
    out.mkdir(parents=True, exist_ok=True)
    card = title.Card.of(spec)
    draw = STYLES["card" if card.kind != "card" and style == "plate" else style]
    n = max(1, settle_ms(brand) * fps // 1000 + 1) if animate else 1
    for i in range(n):
        t = i * 1000 // fps if animate else None
        draw(card, size[0], size[1], t_ms=t, brand=brand).convert("RGBA").save(out / f"{i:06d}.png")
    done.write_text(str(n))
    return out, n

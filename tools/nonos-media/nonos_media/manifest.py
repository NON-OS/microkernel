# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""The manifest of a film: where every frame and every number came from.
One JSON file beside the deliverables, listing the commit of this tree, the
EDL and its sha256, each take (scene, step script sha256, image sha256,
commit it was filmed from, the runner command, master sha256), each figure
on screen with its source line, each still from the tree, each speed
timing with its start and stop frames and how each was found, each sound with its licence, the ffmpeg
version, and every output with its sha256. No absolute path is written:
paths are relative to the film folder, and leaks.scan runs over the text
before it is saved."""

import json
import subprocess
from pathlib import Path

from . import edl as edl_mod
from . import leaks, measure, sound
from .capture import ROOT, sha256


def tool_version():
    out = subprocess.run(["ffmpeg", "-version"], capture_output=True, text=True).stdout
    return out.splitlines()[0].split(" Copyright")[0] if out else "unknown"


def make(edl_path, outputs, base=None):
    e = edl_mod.load_edl(edl_path)
    base = Path(base or e["_dir"])
    takes = {}
    for name, m in e.get("masters", {}).items():
        info = json.loads((base / m["take"] / "take.json").read_text())
        takes[name] = {k: info.get(k) for k in ("scene", "steps_sha256", "image_sha256", "commit",
                                                "tree_dirty", "command", "raster", "frames", "clock")}
        takes[name]["master_sha256"] = m["sha256"]
    figures = []
    for s in e.get("shot", []):
        c = s.get("card", {})
        if "measure" in c:
            got = edl_mod.measured(c, base, e.get("masters", {}))
            figures.append({"label": got.get("label"), "figure": got["figure"], "unit": got.get("unit", ""),
                            "source": got["source"], "pattern": c["measure"]["pattern"]})
    timings = [{"label": p.timer[0], "start_frame": p.timer[1], "stop_frame": p.timer[2],
                "seconds": measure.seconds(p.timer[1], p.timer[2], e["film"]["fps"]),
                "take": p.shot["master"], "method": "start: step mark; stop: "
                + {"settle": "screen still for 0.5 s (freezedetect)",
                   "first-frame": "first frame of what opened (scene change)"}.get(
                    p.shot["timer"].get("stop", "settle"), "step mark")}
               for p in edl_mod.resolve(e, base) if p.timer]
    stills = [{"still": s["still"], "sha256": s.get("sha256")} for s in e.get("shot", []) if "still" in s]
    sounds = [{"file": a["file"], "sha256": a["sha256"], "licence": a.get("licence", sound.LICENCE),
               "origin": a.get("origin", "")} for a in e.get("audio", [])]
    commit = subprocess.run(["git", "-C", str(ROOT), "rev-parse", "HEAD"], capture_output=True,
                            text=True).stdout.strip()
    doc = {
        "film": e["film"]["id"], "title": e["film"]["title"], "licence": e["film"]["licence"],
        "tree_commit": commit, "edl": Path(edl_path).name, "edl_sha256": sha256(edl_path),
        "takes": takes, "stills": stills, "figures": figures, "timings": timings, "sounds": sounds, "tool": tool_version(),
        "outputs": {Path(o).name: sha256(o) for o in outputs},
    }
    text = json.dumps(doc, indent=2, ensure_ascii=False) + "\n"
    found = leaks.scan(text, "manifest")
    if found:
        raise ValueError(f"manifest: would carry {found}")
    return doc, text

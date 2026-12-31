# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""The shipped films, checked without a take: every EDL is what make.py
writes, parses, names a scene that exists for each master, marks only
steps that scene takes, captions only keys the English strings hold, and
asks for rasters the presets know. Every scene names only real step kinds."""

import json
import subprocess
import sys
import unittest
from pathlib import Path

from . import edl, presets

HERE = Path(__file__).resolve().parents[1]
KINDS = {"until", "logged", "after", "wait", "pause", "say", "shot", "key", "hold", "seek", "goto", "type", "move", "abs",
         "click", "press", "release", "regs", "unplug", "qr", "browse", "flip", "strip", "button", "typed", "typed-slip", "wrote", "read", "keyed", "idle", "glide", "then", "line", "absent"}


def scene_steps(scene):
    lines = (HERE / "scenes" / f"{scene}.steps").read_text(encoding="utf-8").splitlines()
    return [l.strip() for l in lines if l.strip() and not l.startswith("#")]


class FilmsTest(unittest.TestCase):
    def test_the_edls_are_current(self):
        r = subprocess.run([sys.executable, str(HERE / "films/make.py"), "--check", "--takes", "/nonexistent"],
                           capture_output=True, text=True)
        self.assertEqual(r.returncode, 0, r.stderr)

    def test_every_film_points_at_real_steps(self):
        strings = json.loads((HERE / "i18n/en/media.json").read_text(encoding="utf-8"))
        films = sorted((HERE / "films").glob("*.toml"))
        self.assertGreaterEqual(len(films), 36)
        for f in films:
            e = edl.load_edl(f)
            for item in e["film"].get("deliver", []):
                presets.rate(item.split(":")[1], item.split(":")[0])
            for s in e.get("shot", []):
                if s.get("caption"):
                    self.assertIn(s["caption"], strings, f.name)
                if "card" in s or "still" in s:
                    continue
                scene = s["master"]
                self.assertIn(scene, e["masters"], f.name)
                steps = scene_steps(scene)
                points = [s["in"], s["out"]] + [s["timer"][k] for k in ("start", "stop") if "timer" in s]
                for p in points:
                    if isinstance(p, int) or str(p).startswith("timer") or p in ("settle", "first-frame"):
                        continue
                    m = edl.MARK.match(p)
                    self.assertTrue(m, (f.name, p))
                    hits = [x for x in steps if x.startswith(m["step"])]
                    self.assertGreaterEqual(len(hits), int(m["nth"] or 1), (f.name, scene, p))

    def test_every_scene_step_is_a_step(self):
        for f in (HERE / "scenes").glob("*.steps"):
            for s in scene_steps(f.stem):
                self.assertIn(s.split(":", 1)[0], KINDS, (f.name, s))


if __name__ == "__main__":
    unittest.main()

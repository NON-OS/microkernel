# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""The Ø in three dimensions for the film open and close, rendered by
Blender headless from the brand geometry (mark.rs, read by brand.py):

    blender -b --factory-startup -P tools/nonos-media/blender/title3d.py -- \\
        --out DIR --raster 1920x1080 --frames 180 [--seed 0]

The ring is the band between two ellipses, RING_RX and RING_RY widened
and narrowed by half of RING_STROKE (the offset of an ellipse is close to
an ellipse at this ratio; the 2D mark keeps the exact distance), the slash
a bar from SLASH_FROM to SLASH_TO, SLASH_STROKE wide; both extruded and
joined. It is black glass on the ground colour, lit by a cyan rim from the
palette, the camera easing in by the Settle curve over the shot. Frames go
to DIR/000001.png on, packed to an FFV1 master as README.md shows; Cycles with
a fixed seed and sample count, one thread, so a frame renders the same
twice. The tokens and curve come from the crate source, never from here."""

import math
import sys
from pathlib import Path

import bpy

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from nonos_media.brand import ease, load  # noqa: E402

DEPTH = 0.12  # extrusion, in mark boxes


def args():
    argv = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    out = {"out": "title3d", "raster": "1920x1080", "frames": 180, "seed": 0}
    for k, v in zip(argv[::2], argv[1::2]):
        out[k.lstrip("-")] = v
    return out


def linear(c):
    """An sRGB byte as a linear float, as Blender colours are."""
    c = c / 255
    return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4


def ellipse(name, rx, ry, n=128):
    verts = [(rx * math.cos(2 * math.pi * i / n), ry * math.sin(2 * math.pi * i / n), 0) for i in range(n)]
    mesh = bpy.data.meshes.new(name)
    mesh.from_pydata(verts, [], [list(range(n))])
    obj = bpy.data.objects.new(name, mesh)
    bpy.context.collection.objects.link(obj)
    return obj


def solid(obj, depth):
    mod = obj.modifiers.new("solid", "SOLIDIFY")
    mod.thickness = depth
    bpy.context.view_layer.objects.active = obj
    bpy.ops.object.modifier_apply(modifier="solid")
    return obj


def boolean(a, b, op):
    mod = a.modifiers.new(op.lower(), "BOOLEAN")
    mod.operation, mod.object = op, b
    bpy.context.view_layer.objects.active = a
    bpy.ops.object.modifier_apply(modifier=mod.name)
    bpy.data.objects.remove(b)
    return a


def mark(m):
    box = m["BOX"]
    s = lambda v: v / box
    half = m["RING_STROKE"] / 2
    outer = solid(ellipse("outer", s(m["RING_RX"] + half), s(m["RING_RY"] + half)), DEPTH)
    inner = solid(ellipse("inner", s(m["RING_RX"] - half), s(m["RING_RY"] - half)), DEPTH * 2)
    inner.location.z = DEPTH / 2
    ring = boolean(outer, inner, "DIFFERENCE")
    (x0, y0), (x1, y1) = m["SLASH_FROM"], m["SLASH_TO"]
    c = box / 2
    ax, ay, bx, by = s(x0 - c), s(c - y0), s(x1 - c), s(c - y1)
    dx, dy = bx - ax, by - ay
    k = s(m["SLASH_STROKE"] / 2) / math.hypot(dx, dy)
    nx, ny = -dy * k, dx * k
    quad = [(ax + nx, ay + ny, 0), (bx + nx, by + ny, 0), (bx - nx, by - ny, 0), (ax - nx, ay - ny, 0)]
    mesh = bpy.data.meshes.new("slash")
    mesh.from_pydata(quad, [], [[0, 1, 2, 3]])
    slash = bpy.data.objects.new("slash", mesh)
    bpy.context.collection.objects.link(slash)
    return boolean(ring, solid(slash, DEPTH), "UNION")


def material(b):
    mat = bpy.data.materials.new("black-glass")
    mat.use_nodes = True
    p = mat.node_tree.nodes["Principled BSDF"]
    p.inputs["Base Color"].default_value = (*[linear(v) for v in b.color("surface")], 1)
    p.inputs["Roughness"].default_value = 0.08
    p.inputs["Metallic"].default_value = 0.0
    return mat


def scene(b, raster, frames, seed):
    w, h = (int(v) for v in raster.split("x"))
    sc = bpy.context.scene
    sc.render.engine = "CYCLES"
    sc.cycles.samples, sc.cycles.seed, sc.cycles.use_denoising = 128, int(seed), False
    sc.render.threads_mode, sc.render.threads = "FIXED", 1
    sc.render.resolution_x, sc.render.resolution_y, sc.render.resolution_percentage = w, h, 100
    sc.render.image_settings.file_format, sc.render.image_settings.color_mode = "PNG", "RGB"
    sc.render.use_stamp = False
    sc.frame_start, sc.frame_end = 1, int(frames)
    world = bpy.data.worlds.new("ground")
    world.use_nodes = True
    world.node_tree.nodes["Background"].inputs[0].default_value = (*[linear(v) for v in b.color("ground")], 1)
    sc.world = world
    rim = bpy.data.lights.new("rim", "AREA")
    rim.color = tuple(linear(v) for v in b.color("cyan"))
    rim.energy, rim.size = 400, 2.0
    light = bpy.data.objects.new("rim", rim)
    light.location = (1.6, 1.2, -0.6)
    light.rotation_euler = (math.radians(120), 0, math.radians(125))
    sc.collection.objects.link(light)
    cam = bpy.data.objects.new("cam", bpy.data.cameras.new("cam"))
    sc.collection.objects.link(cam)
    sc.camera = cam
    for f in range(1, int(frames) + 1):
        t = ease("settle", (f - 1) * 1024 // max(1, int(frames) - 1)) / 1024
        cam.location = (0.0, -0.15 * (1 - t), 3.2 - 0.6 * t)
        cam.rotation_euler = (math.radians(4 * (1 - t)), 0, 0)
        cam.keyframe_insert("location", frame=f)
        cam.keyframe_insert("rotation_euler", frame=f)
    return sc


def main():
    a = args()
    b = load()
    bpy.ops.wm.read_factory_settings(use_empty=True)
    obj = mark(b.mark)
    obj.data.materials.append(material(b))
    sc = scene(b, a["raster"], a["frames"], a["seed"])
    out = Path(a["out"]).resolve()
    out.mkdir(parents=True, exist_ok=True)
    sc.render.filepath = str(out / "######")
    bpy.ops.render.render(animation=True)


if __name__ == "__main__":
    main()

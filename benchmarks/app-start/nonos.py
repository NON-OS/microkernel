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
"""The CMP-APP walk on NONOS, apart from the machine so it can be tested.
At the Terminal console each app is opened by the name the launcher lists
it under, timed from the Return that runs the name to the first
`[APP] <title>: first frame at` line the app says on the serial; then it
is ended in Processes by its service name and its window seen closed, so the
next open is a new process: the Terminal ends only what it started. The serial carries no clock of its own, so the time is
the host clock on each side of a read of the log, every POLL_S: a figure
is good to POLL_S and the time QEMU takes to write the line.

On GNOME the figure ends on the first frame of the picture that then holds
(walk.py); here it ends on the first frame the app presents. Both are the
first frame of the opened window, not the same event, and the results say
so beside the figures."""

import time

POLL_S = 0.01
OPEN_S = 60
CLOSE_S = 60

# (label of the row, name typed, title the app says, launcher label, service)
APPS = (
    ("Files", "files", "File Manager", "Files", "file_manager"),
    ("Text Editor", "editor", "Text Editor", "Editor", "text_editor"),
    ("Calculator", "calculator", "Calculator", "Calculator", "calculator"),
    ("Settings", "settings", "NØNOS Settings", "Settings", "settings"),
    ("System Monitor", "processes", "NØNOS Processes", "Processes", "process_manager"),
    ("Videos", "video", "Video", "Video", "video_player"),
    ("Web", "browser", "NONOS Browser", "Browser", "browser"),
    # Last: the launcher lists it as an app opened with a file, so an open
    # by its name alone may draw nothing, and it stops only itself here.
    ("Image Viewer", "image-viewer", "Images", "Image Viewer", "image_viewer"),
)


PROCESSES = "process_manager"


def find(service):
    """The steps that bring `service` up in Processes. Processes itself is in
    front once opened, and closes by Escape."""
    if service == PROCESSES:
        return ()
    return ("key:ctrl+alt+esc", f"type:/app.{service}", "key:ret")


def end(service):
    """The step that ends what find() brought up: k, and k again to confirm."""
    return "key:esc" if service == PROCESSES else "type:kk"


def after(serial, text, since, t0, secs, clock=time.monotonic, sleep=time.sleep):
    """Seconds from `t0` to the read that first shows `text` past byte
    `since` of `serial()`, or None when `secs` from `t0` pass first."""
    while clock() - t0 < secs:
        if text in serial()[since:]:
            return clock() - t0
        sleep(POLL_S)
    return None


def walk(step, serial, apps=APPS, clock=time.monotonic, sleep=time.sleep):
    """([(label, seconds)] of the apps that opened, and the label it stopped
    at, or None): an app that never says its first frame stops the walk,
    as does a window that is not seen closed, since the screen is then not
    the one the next open expects. `step(s)` runs a nonos-drive step."""
    figures = []
    for label, name, title, shown, service in apps:
        step(f"type:{name}")
        since, t0 = len(serial()), clock()
        step("key:ret")
        took = after(serial, f"[APP] {title}: first frame at", since, t0, OPEN_S, clock, sleep)
        if took is None:
            return figures, label
        figures.append((label, took))
        for s in ("wait:3", *(s for a in find(service) for s in (a, "wait:6"))):
            step(s)
        since, t0 = len(serial()), clock()
        step(end(service))
        if after(serial, f"[WIN-CLOSE] {shown} closed", since, t0, CLOSE_S, clock, sleep) is None:
            return figures, f"{label}, its close"
        for s in ("wait:3", *(() if service == PROCESSES else ("key:esc", "wait:3")), "key:ctrl+alt+t", "wait:6"):
            step(s)
    return figures, None


def row_body(apps=APPS):
    """The steps of the app-open row of the test image (app-open.steps) after
    its prelude: each app opened, its first frame awaited, and ended, the
    same steps as walk() takes, with the waits of the drive instead of a
    clock. Image Viewer is left out: it is opened with a file."""
    out = []
    for label, name, title, shown, service in apps:
        if service == "image_viewer":
            continue
        out += [f"type:{name}", "key:ret", f"until:[APP] {title}: first frame at:{OPEN_S}", "wait:3"]
        for s in find(service):
            out += [s] + (["then:Processes: window open at:120", "wait:5"] if s.startswith("key:ctrl") else [])
        out += [end(service), f"until:[WIN-CLOSE] {shown} closed:{CLOSE_S}"]
        if service != PROCESSES:
            out += ["key:esc", "then:[WIN-CLOSE] Processes closed:60"]
        out += ["wait:3", "key:ctrl+alt+t", "then:[APP] Terminal: window raised:60"]
    return out

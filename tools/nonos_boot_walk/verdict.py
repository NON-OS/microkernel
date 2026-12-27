# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""What the two serial logs of a boot walk must show, in the order they must
show it. Pure: the host tests hand it recorded and planted logs."""

SCREENS = ("keyboard", "time zone", "name", "host", "lock", "mode", "network", "route", "privacy",
           "appearance", "qwen", "apps", "local software", "review")
UNLOCKED = "[SHELL] lock screen: unlocked"
LOCKED = "[SHELL] lock screen up"
# What `log Handoff` says on serial for the kernel's handoff line, which is
# `[NONOS] Handoff OK` (src/nonos_main.rs): `[LOG] ` and the line
# (capsule_terminal command/builtin/log_lines.rs). The word typed is not it.
COMMAND = "[LOG] [NONOS] Handoff OK"
# The shell's line when the Power key puts its confirmation up
# (capsule_desktop_shell state/power_off.rs).
ASKED = "[SHELL] power off asked:"
# The marks of the lines that say which screen is up, setup's, the shell's,
# the Terminal's command and the leave phase's: the last one names where a
# walk that stopped was.
MARKS = ("[SETUP-WIZARD]", "[SETUP]", "[SHELL]", "[LOG]", "[POWER]")
LEFT = "[POWER] leave:"


def at(text, needle, start=0):
    """Where `needle` is in `text` at or after `start`, or -1."""
    return text.find(needle, start) if start >= 0 else -1


def walked(first):
    """Where the review screen came, every screen before it in its order, or -1."""
    end = 0
    for i, name in enumerate(SCREENS, 1):
        end = at(first, f"[SETUP] screen {i} of 14: {name}", end)
    return end


def verdicts(first, off, again):
    """[(what, held)] for the first boot's log, whether QEMU held the machine
    powered off after it, and the second boot's log."""
    review = walked(first)
    open_ = at(first, UNLOCKED, review)
    ran = at(first, COMMAND, open_)
    asked = at(first, ASKED, ran)
    left = at(first, LEFT, asked)
    second = at(again, "[SETUP] screen 2 of 14", at(again, "[SETUP] screen 1 of 14"))
    return [
        ("setup walked by keys through every screen to its review", review >= 0),
        ("the desktop opened from its lock screen after setup", open_ >= 0),
        ("the Terminal ran the command on the desktop", ran >= 0),
        ("the Power key asked to power off after it", asked >= 0),
        ("power off went through the leave phase after it", left >= 0),
        ("the machine powered itself off", bool(off)),
        ("the second boot ran setup again, on its second screen by a key", second >= 0),
        ("the second boot opened no desktop kept from the first", bool(again) and LOCKED not in again),
    ]


def screen(text):
    """The last line of `text` with one of MARKS: the screen a walk last saw."""
    lines = [l.strip() for l in text.splitlines()]
    return next((l for l in reversed(lines) if l.startswith(MARKS)), None)

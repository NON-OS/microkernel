# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""What the two serial logs of a boot walk must show, in the order they must
show it. Pure: the host tests hand it recorded and planted logs."""

import re

SCREENS = ("keyboard", "time zone", "name", "host", "lock", "mode", "network", "route", "privacy",
           "appearance", "qwen", "apps", "local software", "review")
UNLOCKED = "[SHELL] lock screen: unlocked"
LOCKED = "[SHELL] lock screen up"
# What `log Handoff` says on serial for the kernel's handoff line
# (capsule_terminal command/builtin/log_lines.rs); the word typed is not it.
COMMAND = re.compile(r"\[LOG\] [^\n]*Handoff OK")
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


def verdicts(first, off, login):
    """[(what, held)] for the first boot's log, whether QEMU held the machine
    powered off after it, and the second boot's log."""
    review = walked(first)
    open_ = at(first, UNLOCKED, review)
    m = COMMAND.search(first, open_) if open_ >= 0 else None
    ran = m.start() if m else -1
    left = at(first, LEFT, ran)
    return [
        ("setup walked by keys through every screen to its review", review >= 0),
        ("the desktop opened from its lock screen after setup", open_ >= 0),
        ("the Terminal ran the command on the desktop", ran >= 0),
        ("power off went through the leave phase after it", left >= 0),
        ("the machine powered itself off", bool(off)),
        ("the second boot went past setup", "[SETUP] screen 1 of 14" not in login),
        ("the second boot came to the login", LOCKED in login),
        ("the login opened to the passphrase setup kept", at(login, UNLOCKED, login.find(LOCKED)) >= 0),
    ]

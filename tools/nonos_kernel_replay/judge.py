# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""A boot read from its serial log, by the words of words.py only.

A control passes when the kernel ran and nothing was refused. A case passes
when the loader refused it with the line of its check and no other, and the
kernel never ran. An empty log, a boot that neither refused nor booted, and a
boot in development mode pass nothing."""

from . import words


def refusals(log):
    return sorted({f"[FATAL] {m}" for m in words.FATAL.findall(log)})


def control(log):
    """(True, why) when the image under test booted as it is."""
    if not log.strip():
        return False, "nothing on serial"
    if words.BYPASSED in log:
        return False, "the loader ran in development mode, which skips the signature"
    said = refusals(log)
    if said:
        return False, f"the image as sealed was refused: {', '.join(said)}"
    if words.BOOTED not in log:
        return False, "the kernel never ran"
    return True, "the kernel ran"


def case(c, log):
    """(True, why) when the loader refused case `c` by its own check."""
    if not log.strip():
        return False, "nothing on serial"
    if words.BYPASSED in log:
        return False, "the loader ran in development mode, which skips the signature"
    want, said = words.REFUSED[c.refused], refusals(log)
    floor = "; the loader said: " + words.NO_FLOOR if c.refused == "rollback" and words.NO_FLOOR in log else ""
    if words.BOOTED in log:
        return False, "the kernel ran: the loader did not refuse it" + floor
    if not said:
        return False, "the loader neither refused the kernel nor booted it" + floor
    if said != [want]:
        return False, f"refused by {', '.join(said)}, not only {want!r}" + floor
    return True, f"refused: {want}"

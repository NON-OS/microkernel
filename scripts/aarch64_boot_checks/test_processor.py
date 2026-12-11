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
"""Test timer and SME proof verdicts."""

from .core import CORE_MARKERS
from .processor_checks import FIQ_MOVED, FIQ_TOOK, SME_REDIRECT, SME_SWITCH


def processor_cases():
    """Return the boot log cases and expected verdicts."""
    good_core = CORE_MARKERS[:]
    sme1 = "[SME-PROOF] svl=64 sme2=0 saved=yes entering-zeroed=yes restored=yes"
    sme_thread = "[SME-REDIRECT] thread: marked=yes entry-clean=yes handler-sme=yes z-p-za=yes zt0=none q=yes " \
        "svcr-fpsr-fpcr=yes tpidr2=yes"
    good_sme = [sme1, SME_SWITCH, SME_REDIRECT, sme_thread]
    good_sme2 = [sme1.replace("sme2=0", "sme2=1"), SME_SWITCH, SME_REDIRECT, sme_thread.replace("zt0=none", "zt0=yes")]
    return [
        ("proof-timer-fiq", FIQ_MOVED + good_core + FIQ_TOOK, True),
        ("proof-timer-fiq", FIQ_MOVED + good_core, False),
        ("proof-timer-fiq", FIQ_MOVED[:3] + [FIQ_MOVED[3].replace("in Group 0", "left in Group 1")]
         + good_core + FIQ_TOOK, False),
        ("proof-timer-fiq", FIQ_MOVED + good_core + FIQ_TOOK[:2], False),
        ("proof-timer-fiq", FIQ_MOVED + good_core[:2] + ["[TRAP] FIQ EL1 elr=0x0000000040100000"] + FIQ_TOOK,
         False),
        ("proof-timer-fiq", FIQ_MOVED + FIQ_TOOK, False),
        ("proof-sme", good_sme + good_core, True),
        ("proof-sme-nofa64", ["[SME] svl=64 ezt0=0 smever=0 fa64=0"] + good_sme + good_core, True),
        ("proof-sme-nofa64", ["[SME] svl=64 ezt0=0 smever=0 fa64=1"] + good_sme + good_core, False),
        ("proof-sme-nofa64", good_sme + good_core, False),
        ("proof-sme-nofa64", ["[SME] svl=64 ezt0=0 smever=0 fa64=0"] + good_sme[:3] + good_core, False),
        ("proof-sme", good_sme2 + good_core, True),
        ("proof-sme", good_core, False),
        ("proof-sme", good_sme, False),
        ("proof-sme", ["[SME-PROOF] no SME on this core"] + good_core, False),
        *[("proof-sme", good_sme[:n] + good_core, False) for n in (1, 2, 3)],
        *[("proof-sme", [sme1.replace(a, b)] + good_sme[1:] + good_core, False)
          for a, b in (("svl=64", "svl=32"), ("restored=yes", "restored=no"), ("zeroed=yes", "zeroed=no"))],
        ("proof-sme", [sme1, SME_SWITCH.replace("b=yes", "b=no")] + good_sme[2:] + good_core, False),
        *[("proof-sme", good_sme[:2] + [SME_REDIRECT.replace(a, b), sme_thread] + good_core, False)
          for a, b in (("restored=yes", "restored=no"), ("delivered=yes", "delivered=no"))],
        ("proof-sme", good_sme[:2] + [sme_thread, SME_REDIRECT] + good_core, False),
        ("proof-sme", good_sme + [sme_thread] + good_core, False),
        *[("proof-sme", good_sme[:3] + [sme_thread.replace(f" {k}=yes", f" {k}=no")] + good_core, False)
          for k in ("marked", "entry-clean", "handler-sme", "z-p-za", "q", "svcr-fpsr-fpcr", "tpidr2")],
        *[("proof-sme", good[:3] + [sme_thread.replace("zt0=none", z)] + good_core, False)
          for good, z in ((good_sme, "zt0=yes"), (good_sme2, "zt0=none"), (good_sme2, "zt0=no"))],
    ]

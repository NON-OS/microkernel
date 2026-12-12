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
"""Cap table arms joined by ||, held to the one shape the ABI publishes. Read
by cap_audit_selftest; what an any-of gate asks of a capsule is in
cap_audit_selftest_any.py.

MkEnroll admits DeviceSecret or Enrol. Read as anything but that pair, the
audit either stops on a gate the kernel applies or credits a capsule with a
gate the kernel does not apply."""

import check_syscall_caps as table
from cap_audit_selftest_any import check_any_gate
from syscall_caps_combine import CANNOT, NOT_PLAIN, NOT_SINGLE, combine

EITHER = "self.grants(Capability::Enrol) || self.grants(Capability::Network)"
PRED = "    pub fn can_{}(&self) -> bool {{\n        {}\n    }}\n"
PREDS = {"device_secret": "self.grants(Capability::DeviceSecret) && self.is_valid()",
         "enrol": "self.grants(Capability::Enrol) && self.is_valid()",
         "network": "self.grants(Capability::Network) && self.is_valid()",
         "either": EITHER,
         "both": "self.grants(Capability::Enrol) && self.grants(Capability::Network)",
         "odd": "self.grants(Capability::Enrol) || self.held() && self.live()",
         "anyone": "self.is_valid()",
         "leaky": "self.grants(Capability::Network) || self.is_valid()",
         "scan_bus": "self.grants(Capability::Network) && self.is_valid()",
         "app_install": "self.grants(Capability::AppInstall) && self.is_valid()",
         "wide": EITHER + " || self.is_valid()",
         "loose": EITHER + " && self.is_valid()",
         "offline": "self.grants(Capability::Enrol) && !self.reaches_network()"}
PAIR = ("any", frozenset({"DeviceSecret", "Enrol"}))
OR = "caps.can_device_secret() || caps.can_enrol(),"
REFUSED = {
    "caps.can_device_secret() || caps.can_enrol() && caps.can_network(),": NOT_PLAIN,
    "caps.can_device_secret() || (caps.can_enrol() && caps.can_network()),": NOT_PLAIN,
    "!caps.can_device_secret() || caps.can_enrol(),": NOT_PLAIN,
    "caps.can_device_secret() || !caps.can_enrol(),": NOT_PLAIN,
    "caps.can_device_secret() | caps.can_enrol(),": NOT_PLAIN,
    "caps.can_device_secret() || caps.can_enrol() || launcher(),": NOT_PLAIN,
    "caps.can_device_secret() || caps.grants(Capability::Enrol),": NOT_PLAIN,
    "caps.can_device_secret() || caps.can_either(),": NOT_SINGLE,
    "caps.can_device_secret() || caps.can_both(),": NOT_SINGLE,
    "caps.can_device_secret() || caps.can_odd(),": NOT_SINGLE,
    "caps.can_device_secret() || caps.can_anyone(),": NOT_SINGLE,
    "caps.can_enrol() || caps.can_enrol(),": NOT_SINGLE,
    "caps.can_device_secret() || caps.can_leaky(),": NOT_SINGLE,
    "caps.can_device_secret() || launcher(),": NOT_PLAIN,
    "caps.can_device_secret() || (caps.is_valid() && launcher),": NOT_PLAIN,
    "!caps.can_enrol(),": NOT_PLAIN,
    "caps.can_device_secret() && !caps.can_enrol(),": NOT_PLAIN,
    "caps.can_device_secret() || caps.can_offline(),": NOT_SINGLE,
    "caps.can_device_secret() || caps.can_enrol()\n        // cut\n        && caps.can_network(),": NOT_PLAIN,
    "caps.can_leaky(),": CANNOT, "caps.can_wide(),": CANNOT, "caps.can_loose(),": CANNOT,
    "caps.can_app_install() || (caps.is_valid() && launcher) || caps.can_enrol(),": NOT_PLAIN,
}


def _demanded(tmp, n, expr, after=""):
    """The gates and problems check_syscall_caps reads from one planted arm."""
    root = tmp / f"or{n}"
    checks = root / "src/syscall/caps/checks"
    checks.mkdir(parents=True)
    (checks / "c.rs").write_text("".join(PRED.format(k, v) for k, v in PREDS.items()))
    (root / "t").mkdir()
    (root / "t/mk.rs").write_text(f"    Some(match n {{\n        SyscallNumber::MkEnroll => "
                                  f"{expr}\n{after}        _ => return None,\n    }})\n")
    return table.demanded(root, "t")


def check_or(tmp):
    """An or of single capabilities is any one of them; any other shape stops."""
    cases = [OR, "caps.can_device_secret()\n            || caps.can_enrol(),"]
    for n, expr in enumerate(cases):
        assert _demanded(tmp, n, expr) == ({"MkEnroll": PAIR}, []), expr
    after = "        // next\n        SyscallNumber::MkExit => caps.can_enrol(),\n"
    gates, problems = _demanded(tmp, 8, OR, after)
    assert gates["MkEnroll"] == PAIR and not problems, (gates, problems)
    three = _demanded(tmp, 9, "caps.can_device_secret() || caps.can_enrol() || caps.can_network(),")
    assert three[0]["MkEnroll"] == ("any", PAIR[1] | {"Network"}), three
    for n, (expr, why) in enumerate(REFUSED.items(), 10):
        assert _demanded(tmp, n, expr) == ({}, [f"MkEnroll {why}"]), expr
    scan = _demanded(tmp, 7, "caps.can_device_secret() || caps.can_scan_bus(),")
    assert scan == ({"MkEnroll": ("any", frozenset({"DeviceSecret", "Network"}))}, []), scan
    launch = _demanded(tmp, 6, "caps.can_app_install()\n    || (caps.is_valid() && launcher),")
    assert launch == ({"MkEnroll": ("all", frozenset({"AppInstall"}))}, []), launch
    alone = _demanded(tmp, 5, "caps.can_offline(),")
    assert alone == ({"MkEnroll": ("all", frozenset({"Enrol"}))}, []), alone
    one = ("all", frozenset({"Enrol"}))
    assert combine([one, one], "caps.can_a() || caps.can_b() || caps.can_c(),")[1] == NOT_PLAIN
    check_published(tmp)
    check_any_gate()


def check_published(tmp):
    """The ABI block agrees with the or read from the kernel only as caps_any
    of exactly its pair; every other block is refused against that pair."""
    gates, problems = _demanded(tmp, 60, OR)

    def bad(key, names):
        listed = ", ".join(f'"{n}"' for n in names)
        abi = table.published({"desc.MENR": [(key, f"[{listed}]")]})
        return table.compare({"MENR": "MkEnroll"}, gates, abi, problems)
    assert bad("caps_any", ["DeviceSecret", "Enrol"]) == []
    for key, names in (("caps", ["DeviceSecret"]), ("caps_any", ["DeviceSecret"]),
                       ("caps", ["DeviceSecret", "Enrol"]),
                       ("caps_any", ["DeviceSecret", "Enrol", "Admin"])):
        lines = bad(key, names)
        assert len(lines) == 1 and lines[0].startswith("MENR (MkEnroll) publishes") and \
            lines[0].endswith("demands caps_any ['DeviceSecret', 'Enrol']"), lines

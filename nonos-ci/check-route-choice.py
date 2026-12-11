#!/usr/bin/env python3
# NONOS Operating System (AGPL-3.0-or-later)
"""The network choice of the person is read and mapped to Nym, Tor or Direct in one
crate, userland/route_choice. Anything else that reads the stored byte could
pick a route of its own, and a fallback written there (a Tor refusal turned
into Nym or Direct) would never pass through the one mapping. So no Rust file
outside the allowed places may name the policy field, by its name
(NetworkRoute) or its numeric id (0x0124, 292) beside a policy client or
protocol import.

Allowed: the crate itself; the protocol that defines the field; the policy
store that keeps it; and the two writers, Settings and the setup wizard,
which store a choice and never route by it. Host proofs, tests and fuzz
targets name it to pin all of this, and are not scanned.

Usage: check-route-choice.py [root]   check the tree (default: the repository)
       check-route-choice.py --selftest   also show a planted reader, by name
                                          and by number, is caught
"""
import importlib.util
import os
import re
import sys
import tempfile

TOP = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ALLOWED = (
    "userland/route_choice/",
    "userland/policy_proto/",
    "userland/capsule_policy/src/store/",
    "userland/capsule_policy/src/restore/",
    "userland/capsule_settings/",
    "userland/capsule_setup_wizard/",
)
NAME = re.compile(r"NetworkRoute")
# Any integer literal, with digit separators and a type suffix: compared by value.
INTEGER = re.compile(r"(?<![\w.])(0[xX][0-9a-fA-F_]+|0[bB][01_]+|0[oO][0-7_]+|[0-9][0-9_]*)"
                     r"(?:_?(?:u8|u16|u32|u64|u128|usize|i8|i16|i32|i64|i128|isize))?(?!\w|\.\d)")
FIELD_ID = 0x0124
# A file that can reach the policy service: its client, its protocol, its
# name, or a raw IPC call.
POLICY = re.compile(r"nonos_policy_(client|proto)|policy::set_u8|get_u8\s*\(|b\"policy\""
                    r"|POLICY_SERVICE_NAME|mk_ipc_call")


def value(literal):
    digits = literal.replace("_", "")
    for prefix, base in (("0x", 16), ("0b", 2), ("0o", 8)):
        if digits[:2].lower() == prefix:
            return int(digits[2:], base)
    return int(digits)


def test_target(rel, root):
    """A test target, not shipped code: a crate tests/ or fuzz/ beside
    its Cargo.toml, a host proof crate, a build target/, or a file compiled
    only for tests."""
    parts = rel.split(os.sep)
    if parts[0] == "userland" and len(parts) > 1 and parts[1].endswith("_proofs"):
        return True
    for i, part in enumerate(parts[:-1]):
        if part == "target":
            return True
        if part in ("tests", "fuzz"):
            crate = os.path.join(root, *parts[:i])
            if os.path.exists(os.path.join(crate, "Cargo.toml")):
                return True
    return False


def readers(root):
    """Every `path:line: text` outside the allowed places that names the field."""
    found = []
    for base in ("userland", "src"):
        for dirpath, dirs, files in os.walk(os.path.join(root, base)):
            dirs[:] = [d for d in dirs if d != "target"]
            for name in files:
                if not name.endswith(".rs"):
                    continue
                rel = os.path.relpath(os.path.join(dirpath, name), root)
                if rel.startswith(ALLOWED) or test_target(rel, root):
                    continue
                with open(os.path.join(dirpath, name), encoding="utf-8", errors="replace") as f:
                    text = f.read()
                if "#![cfg(test)]" in text:
                    continue
                policy = bool(POLICY.search(text))
                for n, line in enumerate(text.splitlines(), 1):
                    numbered = policy and any(value(m) == FIELD_ID for m in INTEGER.findall(line))
                    if NAME.search(line) or numbered:
                        found.append(f"{rel}:{n}: {line.strip()}")
    return found


def planted():
    """The planted tree and the names the check must give, from the file
    beside this one (loaded by path: -I keeps this directory off sys.path)."""
    spec = importlib.util.spec_from_file_location(
        "check_route_choice_planted", os.path.join(os.path.dirname(__file__), "check_route_choice_planted.py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module.PLANTED, module.WANT


def selftest():
    """A planted reader is caught by name (glued to another word too), by
    number with a suffix, separators or in decimal, by a raw IPC call with no
    policy import, and inside a production tests/ or proofs/ folder; a
    crate tests/, a cfg(test) file, an unrelated 0x0124 or 1292, the
    crate itself and the pin of a proof crate are not."""
    plants, want = planted()
    with tempfile.TemporaryDirectory() as root:
        for rel, text in plants.items():
            os.makedirs(os.path.dirname(os.path.join(root, rel)), exist_ok=True)
            with open(os.path.join(root, rel), "w") as f:
                f.write(text)
        got = sorted({line.split(":")[0] for line in readers(root)})
    if got != want:
        print(f"check-route-choice selftest: caught {got}, want {want}", file=sys.stderr)
        return False
    return True


def main(argv):
    if argv[1:2] == ["--selftest"]:
        if not selftest():
            return 1
        argv = argv[:1]
    root = argv[1] if len(argv) > 1 else TOP
    found = readers(root)
    for line in found:
        print(f"reads the network choice outside nonos_route_choice: {line}", file=sys.stderr)
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))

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
SKIPPED_DIR = re.compile(r"(^|/)(target|tests|fuzz)(/|$)|^userland/[a-z0-9_]*_proofs(/|$)")
NAME = re.compile(r"\bNetworkRoute\b")
NUMBER = re.compile(r"\b(0x0*124|292)\b")
POLICY = re.compile(r"\bnonos_policy_(client|proto)\b|\bpolicy::set_u8\b|\bget_u8\s*\(")


def readers(root):
    """Every `path:line: text` outside the allowed places that names the field."""
    found = []
    for base in ("userland", "src"):
        for dirpath, dirs, files in os.walk(os.path.join(root, base)):
            rel_dir = os.path.relpath(dirpath, root)
            dirs[:] = [d for d in dirs if not SKIPPED_DIR.search(os.path.join(rel_dir, d))]
            for name in files:
                if not name.endswith(".rs"):
                    continue
                rel = os.path.join(rel_dir, name)
                if rel.startswith(ALLOWED):
                    continue
                with open(os.path.join(dirpath, name), encoding="utf-8", errors="replace") as f:
                    text = f.read()
                policy = bool(POLICY.search(text))
                for n, line in enumerate(text.splitlines(), 1):
                    if NAME.search(line) or (policy and NUMBER.search(line)):
                        found.append(f"{rel}:{n}: {line.strip()}")
    return found


PLANTED = {
    "userland/capsule_x/src/by_name.rs":
        "use nonos_policy_proto::Field;\nfn r(p: u32) -> Option<u8> {\n"
        "    nonos_policy_client::get_u8(p, Field::NetworkRoute)\n}\n",
    "userland/capsule_y/src/by_number.rs":
        "fn r(p: u32) -> Option<u8> {\n    nonos_policy_client::get_u8(p, 0x0124)\n}\n",
    "userland/capsule_y/src/unrelated.rs": "const PCI_DEVICE: u16 = 0x0124;\n",
    "userland/route_choice/src/read.rs": "fn r() { let _ = Field::NetworkRoute; }\n",
    "userland/capsule_z_proofs/src/pin.rs": "const PIN: &str = \"Field::NetworkRoute\";\n",
    "userland/capsule_w/src/data/proofs/read.rs": "fn r() { let _ = Field::NetworkRoute; }\n",
}


def selftest():
    """A planted reader by name, by number and in an app proofs/ folder
    is caught; an unrelated 0x0124, the crate itself and a proof crate pin
    are not."""
    with tempfile.TemporaryDirectory() as root:
        for rel, text in PLANTED.items():
            os.makedirs(os.path.dirname(os.path.join(root, rel)), exist_ok=True)
            with open(os.path.join(root, rel), "w") as f:
                f.write(text)
        got = sorted(line.split(":")[0] for line in readers(root))
    want = ["userland/capsule_w/src/data/proofs/read.rs", "userland/capsule_x/src/by_name.rs",
            "userland/capsule_y/src/by_number.rs"]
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

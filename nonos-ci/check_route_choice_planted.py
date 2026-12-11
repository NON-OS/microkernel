#!/usr/bin/env python3
# NONOS Operating System (AGPL-3.0-or-later)
"""The readers check-route-choice.py --selftest plants in an empty tree, and
the files it must name: each way of reading the network choice outside
nonos_route_choice, beside files that must not be named."""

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
    "userland/capsule_v/src/tests/live.rs": "fn r() { let _ = Field::NetworkRoute; }\n",
    "userland/capsule_v/src/suffix.rs":
        "fn r(p: u32) -> Option<u8> { nonos_policy_client::get_u8(p, 0x0124u16) }\n",
    "userland/capsule_v/src/sep.rs":
        "fn r(p: u32) -> Option<u8> { nonos_policy_client::get_u8(p, 0x01_24) }\n",
    "userland/capsule_v/src/decimal.rs":
        "fn r(p: u32) -> Option<u8> { nonos_policy_client::get_u8(p, 292u32) }\n",
    "userland/capsule_v/src/raw.rs":
        "fn r(port: u64, tx: &mut [u8]) { tx[8..10].copy_from_slice(&0x124u16.to_le_bytes());\n"
        "    nonos_libc::mk_ipc_call_timeout(port, tx.as_ptr(), 10, tx.as_mut_ptr(), 10, 9); }\n",
    "userland/capsule_v/src/glued.rs": "use nonos_policy_proto::Field;\nfn r() { let _ = Field::NetworkRoute2; }\n",
    "userland/capsule_v/tests/host.rs": "fn r() { let _ = Field::NetworkRoute; }\n",
    "userland/capsule_v/Cargo.toml": "[package]\nname = \"v\"\n",
    "userland/capsule_v/src/only_test.rs": "#![cfg(test)]\nfn r() { let _ = Field::NetworkRoute; }\n",
    "userland/capsule_v/src/pci.rs": "const VENDOR: u16 = 0x0124;\nconst X: u32 = 1292;\n",
}

WANT = ["userland/capsule_v/src/decimal.rs", "userland/capsule_v/src/glued.rs",
    "userland/capsule_v/src/raw.rs", "userland/capsule_v/src/sep.rs",
    "userland/capsule_v/src/suffix.rs", "userland/capsule_v/src/tests/live.rs",
    "userland/capsule_w/src/data/proofs/read.rs", "userland/capsule_x/src/by_name.rs",
    "userland/capsule_y/src/by_number.rs"]

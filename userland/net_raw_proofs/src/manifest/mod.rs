// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! Every syscall a raw capsule makes, against the bits its manifest asks for.
//! The kernel ends a capsule whose call is outside its signed manifest
//! (SIGSYS, `[CAP-KILL]`), and only a boot shows it: the first lab boot of net.raw
//! died at its first MkArgs, for want of CoreExec, which MkArgs no longer
//! needs: a valid token reads its own arguments. The gate of each call is the
//! the cap table of kernel (src/syscall/contract/cap_table); a call this table
//! does not know fails, so a new one is looked up before it ships.

mod checks;
mod scan;

use std::path::{Path, PathBuf};

const IPC: u64 = 1 << 3;
pub(super) const DEBUG: u64 = 1 << 8;

/// libc call -> the bits the gate needs of its syscall (0: a valid token alone).
const GATES: &[(&str, u64)] = &[
    ("mk_args", 0),               // MkArgs: a valid token
    ("mk_debug", DEBUG),          // MkDebug: can_debug
    ("mk_ipc_call", IPC),         // MkIpcCall: can_ipc
    ("mk_ipc_call_timeout", IPC), // MkIpcCall: can_ipc
    ("mk_ipc_recv_from", IPC),    // MkIpcRecvFrom: can_ipc
    ("mk_ipc_reply", IPC),        // MkIpcReply: can_ipc
    ("mk_service_lookup", IPC),   // MkServiceLookup: can_ipc
    ("mk_exit", 0),
    ("mk_pid_alive", 0),
    ("mk_time_millis", 0),
    ("mk_cap_check", 0),
    // the safe forms of libc (H-57): the same calls, the same gates.
    ("args_into", 0),             // MkArgs: a valid token
    ("debug_line", DEBUG),        // MkDebug: can_debug
    ("ipc_call", IPC),            // MkIpcCall: can_ipc
    ("ipc_recv_from", IPC),       // MkIpcRecvFrom: can_ipc
    ("ipc_reply", IPC),           // MkIpcReply: can_ipc
    ("service_lookup_into", IPC), // MkServiceLookup: can_ipc
];

/// The safe forms the scan finds besides every `mk_` call.
pub(super) const SAFE_NAMES: &[&str] =
    &["args_into", "debug_line", "ipc_call", "ipc_recv_from", "ipc_reply", "service_lookup_into"];

/// The raw capsules, by directory beside this crate. Named as paths, so the
/// flake builds this crate with each capsule whole (tools/nix/inputs.py): a
/// part of its source would hide the calls the rest makes.
const CAPSULES: &[&str] = &["../capsule_net_raw", "../capsule_lab_probe"];

fn capsule_dir(capsule: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(capsule)
}

/// The bits the manifest lets the capsule hold: required and optional
/// (optional: none when the line is absent), the envelope spawn grants within.
fn granted(capsule: &str) -> u64 {
    let mk = std::fs::read_to_string(capsule_dir(capsule).join("Capsule.mk")).expect("Capsule.mk");
    let mask = |key: &str| {
        mk.lines().find(|l| l.starts_with(key)).map_or(0, |line| {
            let hex = line.split_once(":=").expect(":=").1.trim().trim_start_matches("0x");
            u64::from_str_radix(hex, 16).expect("hex mask")
        })
    };
    assert_ne!(mask("CAPSULE_REQUIRED_CAPS"), 0, "{capsule}: required caps");
    mask("CAPSULE_REQUIRED_CAPS") | mask("CAPSULE_OPTIONAL_CAPS")
}

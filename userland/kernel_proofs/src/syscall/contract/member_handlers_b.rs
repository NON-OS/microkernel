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

//! The second half of the handler files of the member list (member_handlers_a.rs).

/// The rest of the calls, each with its handler file or files.
pub(super) const HANDLERS_B: &[(&str, &[&str])] = &[
    (
        "MkForeignContext",
        &[
            include_str!("../../../../../src/process/foreign_absent_query.rs"),
            include_str!("../../../../../src/process/foreign/signal_call.rs"),
        ],
    ),
    (
        "MkForeignSignal",
        &[
            include_str!("../../../../../src/process/foreign_absent_query.rs"),
            include_str!("../../../../../src/process/foreign/signal_call.rs"),
        ],
    ),
    (
        "MkForeignInterrupt",
        &[
            include_str!("../../../../../src/process/foreign_absent_query.rs"),
            include_str!("../../../../../src/process/foreign/interrupt/call.rs"),
        ],
    ),
    (
        "MkPeerMap",
        &[
            include_str!("../../../../../src/process/foreign_absent_peer.rs"),
            include_str!("../../../../../src/process/foreign/peer_map.rs"),
        ],
    ),
    (
        "MkPeerCopy",
        &[
            include_str!("../../../../../src/process/foreign_absent_peer.rs"),
            include_str!("../../../../../src/process/foreign/peer_copy.rs"),
        ],
    ),
    (
        "MkPeerProtect",
        &[
            include_str!("../../../../../src/process/foreign_absent_peer.rs"),
            include_str!("../../../../../src/process/foreign/peer_protect.rs"),
        ],
    ),
    (
        "MkPeerReadRows",
        &[
            include_str!("../../../../../src/process/foreign_absent_peer.rs"),
            include_str!("../../../../../src/process/foreign/peer_rows.rs"),
        ],
    ),
    (
        "MkPeerUnpin",
        &[
            include_str!("../../../../../src/process/foreign_absent_peer.rs"),
            include_str!("../../../../../src/process/foreign/peer_pin.rs"),
        ],
    ),
    (
        "MkForeignThread",
        &[
            include_str!("../../../../../src/process/foreign_absent.rs"),
            include_str!("../../../../../src/process/foreign/thread.rs"),
        ],
    ),
    (
        "MkPeerTls",
        &[
            include_str!("../../../../../src/process/foreign_absent_peer.rs"),
            include_str!("../../../../../src/process/foreign/peer_tls.rs"),
        ],
    ),
    (
        "MkForeignFork",
        &[
            include_str!("../../../../../src/process/foreign_absent.rs"),
            include_str!("../../../../../src/process/foreign/fork.rs"),
        ],
    ),
    (
        "MkPeerUnmap",
        &[
            include_str!("../../../../../src/process/foreign_absent_peer.rs"),
            include_str!("../../../../../src/process/foreign/peer_unmap.rs"),
        ],
    ),
    (
        "MkForeignExec",
        &[
            include_str!("../../../../../src/process/foreign_absent.rs"),
            include_str!("../../../../../src/process/foreign/exec.rs"),
        ],
    ),
    ("MkServeOne", &[include_str!("../../../../../src/syscall/microkernel/ipc/serve_one.rs")]),
];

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

//! The calls a workbench member may make, over the whole ABI registry.

use super::member::member_may_call;
use crate::syscall::abi::REGISTRY;
use crate::syscall::numbers::SyscallNumber as N;

fn allowed() -> Vec<&'static str> {
    let mut names: Vec<&str> = REGISTRY
        .iter()
        .flat_map(|t| t.iter())
        .filter(|e| member_may_call(e.variant))
        .map(|e| e.name)
        .collect();
    names.sort_unstable();
    names
}

/// The whole list, written out: widening it is an edit to this test as well
/// as to the table, so it is seen in review.
#[test]
fn the_member_list_is_exactly_these_calls() {
    let mut expected = vec![
        "CryptoRandom",
        "MkArgs",
        "MkCapCheck",
        "MkCapsOf",
        "MkClockPage",
        "MkExit",
        "MkForeignContext",
        "MkForeignExec",
        "MkForeignFork",
        "MkForeignInterrupt",
        "MkForeignReply",
        "MkForeignSignal",
        "MkForeignSpawn",
        "MkForeignStart",
        "MkForeignThread",
        "MkForeignWait",
        "MkFutexWait",
        "MkFutexWake",
        "MkGetPid",
        "MkIpcCall",
        "MkIpcRecv",
        "MkIpcRecvFrom",
        "MkIpcRecvReq",
        "MkIpcReply",
        "MkIpcReplyTo",
        "MkIpcSend",
        "MkIpcSendToPid",
        "MkKill",
        "MkMmap",
        "MkMunmap",
        "MkPeerCopy",
        "MkPeerMap",
        "MkPeerProtect",
        "MkPeerReadRows",
        "MkPeerTls",
        "MkPeerUnmap",
        "MkPeerUnpin",
        "MkPidAlive",
        "MkProcInput",
        "MkProcOutput",
        "MkProcStat",
        "MkServeOne",
        "MkServiceLookup",
        "MkSetTls",
        "MkStdinRead",
        "MkStdoutWrite",
        "MkThreadGroup",
        "MkThreadName",
        "MkThreadSpawn",
        "MkTimeMillis",
        "MkTimeMonotonic",
        "MkTimeRtc",
        "MkWait",
        "MkYield",
    ];
    expected.sort_unstable();
    assert_eq!(allowed(), expected);
}

#[test]
fn of_the_crypto_calls_a_member_takes_only_randomness() {
    let crypto: Vec<&str> = REGISTRY
        .iter()
        .flat_map(|t| t.iter())
        .filter(|e| e.name.starts_with("Crypto") && member_may_call(e.variant))
        .map(|e| e.name)
        .collect();
    assert_eq!(crypto, ["CryptoRandom"]);
    assert!(!member_may_call(N::CryptoMachineKey));
}

#[test]
fn a_member_signs_nothing_installs_nothing_and_draws_nothing() {
    for n in [
        N::MkLocalSign,
        N::MkLocalConsent,
        N::MkAppInstall,
        N::MkEnroll,
        N::MkDevRootLocal,
        N::MkDeviceSecret,
        N::MkUserObjRead,
        N::MkServiceRegister,
        N::MkSurfaceShare,
        N::MkPeerPin,
        N::MkLinuxRunNet,
        N::MkCapGrant,
    ] {
        assert!(!member_may_call(n), "{n:?}");
    }
}

/// Each call on the list and the file or files its handler is written in,
/// mapped by hand: what the dispatch arm calls, found by its `fn` name.
const HANDLERS: &[(&str, &[&str])] = &[
    ("CryptoRandom", &[include_str!("../../../../../src/syscall/dispatch/crypto/random.rs")]),
    ("MkIpcSend", &[include_str!("../../../../../src/syscall/microkernel/ipc/send.rs")]),
    ("MkIpcRecv", &[include_str!("../../../../../src/syscall/microkernel/ipc/recv.rs")]),
    (
        "MkIpcCall",
        &[include_str!("../../../../../src/syscall/microkernel/ipc/call/sys_ipc_call.rs")],
    ),
    ("MkIpcRecvFrom", &[include_str!("../../../../../src/syscall/microkernel/ipc/recv_from.rs")]),
    ("MkIpcReply", &[include_str!("../../../../../src/syscall/microkernel/ipc/reply.rs")]),
    (
        "MkIpcSendToPid",
        &[include_str!("../../../../../src/syscall/microkernel/ipc/send_to_pid.rs")],
    ),
    ("MkIpcRecvReq", &[include_str!("../../../../../src/syscall/microkernel/ipc/recv_req.rs")]),
    ("MkIpcReplyTo", &[include_str!("../../../../../src/syscall/microkernel/ipc/reply_to.rs")]),
    ("MkServiceLookup", &[include_str!("../../../../../src/syscall/microkernel/ipc/lookup.rs")]),
    (
        "MkThreadGroup",
        &[include_str!("../../../../../src/syscall/microkernel/ipc/thread_group.rs")],
    ),
    ("MkMmap", &[include_str!("../../../../../src/syscall/microkernel/memory/mmap.rs")]),
    ("MkMunmap", &[include_str!("../../../../../src/syscall/microkernel/memory/munmap.rs")]),
    (
        "MkExit",
        &[
            include_str!("../../../../../src/syscall/microkernel/process.rs"),
            include_str!("../../../../../src/process/core/api.rs"),
        ],
    ),
    ("MkPidAlive", &[include_str!("../../../../../src/syscall/microkernel/process/alive.rs")]),
    ("MkWait", &[include_str!("../../../../../src/syscall/microkernel/wait.rs")]),
    ("MkKill", &[include_str!("../../../../../src/syscall/microkernel/kill.rs")]),
    ("MkGetPid", &[include_str!("../../../../../src/syscall/microkernel/process.rs")]),
    ("MkArgs", &[include_str!("../../../../../src/syscall/microkernel/process/args.rs")]),
    ("MkThreadSpawn", &[include_str!("../../../../../src/syscall/microkernel/process/thread.rs")]),
    ("MkSetTls", &[include_str!("../../../../../src/syscall/microkernel/process/thread.rs")]),
    (
        "MkThreadName",
        &[include_str!("../../../../../src/syscall/microkernel/process/thread_name.rs")],
    ),
    ("MkYield", &[include_str!("../../../../../src/syscall/microkernel/process.rs")]),
    ("MkFutexWait", &[include_str!("../../../../../src/syscall/microkernel/futex/wait.rs")]),
    ("MkFutexWake", &[include_str!("../../../../../src/syscall/microkernel/futex/wake.rs")]),
    ("MkTimeMillis", &[include_str!("../../../../../src/syscall/microkernel/time/read.rs")]),
    ("MkTimeMonotonic", &[include_str!("../../../../../src/syscall/microkernel/time/read.rs")]),
    ("MkClockPage", &[include_str!("../../../../../src/syscall/microkernel/time/clock_page.rs")]),
    ("MkTimeRtc", &[include_str!("../../../../../src/syscall/microkernel/time/rtc.rs")]),
    ("MkProcStat", &[include_str!("../../../../../src/syscall/microkernel/procstat.rs")]),
    ("MkProcOutput", &[include_str!("../../../../../src/syscall/microkernel/proc_output.rs")]),
    ("MkProcInput", &[include_str!("../../../../../src/syscall/microkernel/proc_stdin.rs")]),
    ("MkStdinRead", &[include_str!("../../../../../src/syscall/microkernel/proc_stdin/read.rs")]),
    ("MkStdoutWrite", &[include_str!("../../../../../src/syscall/microkernel/stdout_write.rs")]),
    ("MkCapsOf", &[include_str!("../../../../../src/syscall/microkernel/caps_of/mod.rs")]),
    (
        "MkCapCheck",
        &[include_str!("../../../../../src/syscall/microkernel/capability/handlers.rs")],
    ),
    (
        "MkForeignSpawn",
        &[
            include_str!("../../../../../src/process/foreign_absent.rs"),
            include_str!("../../../../../src/process/foreign/spawn.rs"),
        ],
    ),
    (
        "MkForeignStart",
        &[
            include_str!("../../../../../src/process/foreign_absent.rs"),
            include_str!("../../../../../src/process/foreign/spawn_start.rs"),
        ],
    ),
    (
        "MkForeignWait",
        &[
            include_str!("../../../../../src/process/foreign_absent.rs"),
            include_str!("../../../../../src/process/foreign/wait.rs"),
        ],
    ),
    (
        "MkForeignReply",
        &[
            include_str!("../../../../../src/process/foreign_absent.rs"),
            include_str!("../../../../../src/process/foreign/trap_reply.rs"),
        ],
    ),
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

/// What a handler names when the kernel answers by asking a capsule for the
/// caller: the two transports and the capsule clients.
const PROXIES: &[&str] = &[
    "transport::round_trip",
    "round_trip(",
    "transport_nowait",
    "nowait::post",
    "capsule::client",
    "crypto_capsule",
    "vfs_capsule",
    "keyring_capsule",
    "market_capsule",
    "nvme_capsule",
    "ahci_capsule",
    "virtio_blk_capsule",
    "virtio_net_capsule",
    "e1000_capsule",
    "rtl8169_capsule",
    "rtl8139_capsule",
    "xhci_capsule",
    "usb_hid",
    "ps2_kbd_capsule",
];

/// No call on the list is answered by a capsule on the behalf of the caller, so a
/// member call never reaches a shared service process as the kernel. A
/// proxy added to one of these handlers fails here, not in review. The check
/// reads the file of each handler, not everything it calls: CryptoRandom
/// generator, in entropy_capsule::fast, polls the entropy capsule held
/// bytes without a request, and is outside what this test reads.
#[test]
fn no_call_on_the_list_is_answered_by_a_capsule() {
    let mut mapped: Vec<&str> = HANDLERS.iter().map(|(n, _)| *n).collect();
    mapped.sort_unstable();
    assert_eq!(mapped, allowed(), "every call on the list has its handler mapped here");
    for (name, files) in HANDLERS {
        assert!(!files.is_empty(), "{name}");
        for src in *files {
            for proxy in PROXIES {
                assert!(!src.contains(proxy), "{name}'s handler names {proxy}");
            }
        }
    }
}

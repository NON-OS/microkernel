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

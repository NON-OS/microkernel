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
//! The landmark half of the trace samples: what the kernel and the engine
//! report, and what the user and peers do.

use nonos_eventlog::*;

pub fn machine() -> Vec<(&'static str, Event<'static>)> {
    let boxed = BoxRun {
        started: true,
        exit: 1,
        refused: [0, 2, 0, 0, 0, 0, 1, 0, 0, 0],
        policy: [1; 32],
        preset: "strict",
    };
    vec![
        (
            "refusal",
            Event::Refusal(Refusal {
                pid: 41,
                syscall: 0x474F_4C4D,
                killed: false,
                capsule: "hello",
            }),
        ),
        (
            "capsule_start",
            Event::CapsuleStart(CapsuleStart {
                pid: 42,
                caps: 1,
                measurement: [1; 32],
                capsule: "b",
            }),
        ),
        ("capsule_exit", Event::CapsuleExit(CapsuleExit { pid: 41, code: 0 })),
        ("box_run", Event::BoxRun(boxed)),
        (
            "compute_load",
            Event::ComputeLoad(ComputeLoad { busy_permille: 600, processes: 9, mem_kb: 1 }),
        ),
        (
            "engine_stats",
            Event::EngineStats(EngineStats {
                load_permille: 980,
                tokens_per_s_milli: 1,
                ctx_used: 1,
                ctx_max: 2,
                mem_mib: 1,
                model: "m",
            }),
        ),
        ("box_run", Event::BoxRun(boxed)),
    ]
}

pub fn owner() -> Vec<(&'static str, Event<'static>)> {
    let receipt = [7; 32];
    vec![
        ("test_sealed", Event::TestSealed(TestSealed { digest: [12; 32], suite: "wire" })),
        (
            "wallet",
            Event::Wallet(Wallet {
                op: WalletOp::Earned,
                amount: 1 << 40,
                counterparty: [2; 32],
                receipt,
                memo: "",
            }),
        ),
        (
            "sealed_approval",
            Event::SealedApproval(SealedApproval {
                approved: true,
                digest: [3; 32],
                suite: "wire",
            }),
        ),
        (
            "command halt",
            Event::Command(Command { op: CommandOp::Halt, agent: 2, task: 3, arg: "" }),
        ),
        (
            "peer_visit",
            Event::PeerVisit(PeerVisit {
                inbound: true,
                peer: [4; 32],
                city: [5; 16],
                through_seq: 1,
            }),
        ),
        (
            "message",
            Event::Message(Message { inbound: true, peer: [4; 32], digest: [6; 32], text: "hi" }),
        ),
    ]
}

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
//! One event of every kind, with every field away from zero, so a field
//! dropped or swapped in either direction shows.

use nonos_eventlog::*;

pub const HEADER: LogHeader = LogHeader { log_id: [7; 16], start_ms: 1_796_000_000_000 };

pub fn every_kind() -> Vec<Event<'static>> {
    vec![
        Event::TaskOpen(TaskOpen {
            task: 3,
            agent: 2,
            role: Role::Builder,
            parent: 1,
            title: "parse the wire header",
        }),
        Event::TaskClose(TaskClose { task: 3, agent: 2, outcome: Outcome::Failed }),
        Event::Edit(Edit {
            task: 3,
            agent: 2,
            added: 40,
            removed: 7,
            size: 2210,
            path: "src/a.rs",
        }),
        Event::TestRun(TestRun {
            task: 3,
            passed: 11,
            failed: 2,
            ignored: 1,
            duration_ms: 950,
            sealed: true,
            suite: "wire",
        }),
        Event::TestSealed(TestSealed { digest: [11; 32], suite: "wire" }),
        Event::Refusal(Refusal { pid: 41, syscall: 0x474F_4C4D, killed: true, capsule: "hello" }),
        Event::CapsuleStart(CapsuleStart {
            pid: 41,
            caps: 0x1819,
            measurement: [9; 32],
            capsule: "hello",
        }),
        Event::CapsuleExit(CapsuleExit { pid: 41, code: -9 }),
        Event::BoxRun(BoxRun {
            started: true,
            exit: 1,
            refused: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10],
            policy: [4; 32],
            preset: "strict",
        }),
        Event::ComputeLoad(ComputeLoad { busy_permille: 870, processes: 12, mem_kb: 401_000 }),
        Event::EngineStats(EngineStats {
            load_permille: 1000,
            tokens_per_s_milli: 31_500,
            ctx_used: 2048,
            ctx_max: 8192,
            mem_mib: 5100,
            model: "planner",
        }),
        Event::EngineWave(EngineWave { wave: 7, sessions: 32, rows: 40, tokens: 32 }),
        Event::EngineReplay(EngineReplay {
            record: [5; 32],
            cpu_class: 4,
            kernel_set: 1,
            tokens: 24,
            matched: true,
            first_diverging: 24,
        }),
        Event::EngineAgent(EngineAgent {
            wave: 7,
            session: 2,
            request: 4,
            produced: 9,
            last_wave: 6,
            tokens_per_s_milli: 4_000,
            priority: 1,
            state: 1,
        }),
        Event::BuildDone(BuildDone {
            task: 3,
            ok: true,
            duration_ms: 12_000,
            artifact: [1; 32],
            receipt: [2; 32],
            target: "x86_64-nonos-user",
        }),
        Event::Receipt(Receipt {
            id: [5; 32],
            elf_digest: [6; 32],
            admission: Admission::LocalBuild,
        }),
        Event::Wallet(Wallet {
            op: WalletOp::Escrowed,
            amount: 5 * 10u128.pow(18),
            counterparty: [3; 32],
            receipt: [5; 32],
            memo: "sealed tests",
        }),
        Event::Permission(Permission { granted: false, caps: 0x40, subject: "agent 2" }),
        Event::SealedApproval(SealedApproval { approved: true, digest: [6; 32], suite: "wire" }),
        Event::Command(Command { op: CommandOp::Rezone, agent: 2, task: 3, arg: "src/net" }),
        Event::PeerVisit(PeerVisit {
            inbound: true,
            peer: [8; 32],
            city: [9; 16],
            through_seq: 77,
        }),
        Event::Message(Message { inbound: false, peer: [8; 32], digest: [10; 32], text: "hello" }),
    ]
}

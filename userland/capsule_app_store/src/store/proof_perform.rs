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

//! The call a step asks for, made, and the event it came to; None when
//! nothing came. A STATUS waits CALL_MS: the job answers it at once while
//! its worker thread proves (capsule_prove worker.rs). One that still times
//! out is given up and the next tick asks again; the kernel drops the first
//! late reply where it lands (recv_reply.rs), so the two never cross.

use nonos_libc::{
    mk_prove_job, mk_uptime_ms, slice::service::service_lookup_into, PROVE_JOB_PROVE,
};
use nonos_proof_abi::wire::{ProveRequest, GET, PROVE, STATUS};

use super::super::market::next_id;
use super::proof_call::{call, call_as, status, ETIMEDOUT};
use super::proof_event::{Call, Event};
use super::proof_state::Run;

const SERVICE: &[u8] = b"app.prove.job";
/// Init spawns the prover on the ask; not up in this long, it did not start.
const ASK_MS: i64 = 10_000;
/// The QUIET_MS of the job (capsule_prove/src/job/exit_rule.rs).
const QUIET_MS: i64 = 10 * 60 * 1000;
/// PROVE and STATUS are answered at once, and GET from a finished job. A
/// job still claiming its 2816 MiB heap (a minute on TCG) answers neither
/// in time; the window is not held for it (ProveLate, StatusLate).
const CALL_MS: u64 = 2_000;

pub fn perform(run: &mut Run, c: Call, market: u32) -> Option<Event> {
    let now = mk_uptime_ms();
    let job = run.job.to_le_bytes();
    Some(match c {
        Call::None => return None,
        Call::Policy => Event::Policy(run.boxed(market)),
        Call::AskJob => {
            run.late_ms = now.saturating_add(ASK_MS);
            Event::Job(mk_prove_job(PROVE_JOB_PROVE))
        }
        Call::Lookup => {
            let (mut port, mut pid) = (0u32, 0u32);
            let rc = service_lookup_into(SERVICE, Some(&mut port), Some(&mut pid));
            run.port = port;
            return (rc == 0 && pid != 0).then_some(Event::Up);
        }
        Call::Prove => {
            let ask = ProveRequest { listing_id: &run.listing_key, policy: &run.policy };
            let sent = next_id();
            let got = call_as(run.port, PROVE, sent, &ask.encode(), CALL_MS);
            run.late_ms = now.saturating_add(QUIET_MS);
            if got == Err(ETIMEDOUT) {
                // The job takes it when its heap is had: its job id is `sent`.
                run.job = sent;
                return Some(Event::ProveLate);
            }
            let id = got.and_then(|b| b.try_into().map(u32::from_le_bytes).map_err(|_| -74));
            Event::Proved(id.map(|id| run.job = id))
        }
        Call::Status => match call(run.port, STATUS, &job, CALL_MS) {
            Err(ETIMEDOUT) => Event::StatusLate,
            got => {
                run.late_ms = mk_uptime_ms().saturating_add(QUIET_MS);
                Event::Status(got.and_then(|b| status(&b)))
            }
        },
        Call::Get(at) => {
            let got = call(run.port, GET, &[job, at.to_le_bytes()].concat(), CALL_MS);
            Event::Got(got.map(|chunk| run.take(chunk)))
        }
    })
}

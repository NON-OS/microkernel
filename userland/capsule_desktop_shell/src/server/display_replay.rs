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

//! The kept displays put back on the compositor (state/display_keep.rs),
//! before the first frame and on each tick the policy store answered: each
//! field read, and sent on as the same compositor op the Settings relay
//! uses, when the rule says it is due.
//! While the store answers that it is not ready, nothing is sent.

use nonos_libc::{mk_idle_ms, mk_uptime_ms};
use nonos_policy_client::call_within;
use nonos_policy_proto::{Field, IPC_PAYLOAD_MAX, KIND_U8, OP_GET};

use super::handlers::launcher_request::lookup_pid;
use super::handlers::relay_table::relayed;
use crate::compositor_client::wire::call_boot;
use crate::protocol::{OP_ACCESSIBILITY, OP_DISPLAY_LAYOUT, OP_DISPLAY_SCALE};
use crate::state::display_keep::{body, FIELDS};
use crate::state::display_start::{step, Step};
use crate::state::display_told::{final_answer, Replay};
use crate::state::indicators::policy::{clock_24h, Read};
use crate::state::Context;

const COMPOSITOR: &[u8] = b"compositor";
/// The tick's other reads wait no longer than this.
const READ_MS: u64 = 64;
/// Setup's own calls are numbered below it (setup/prime/peers.rs).
const FIRST_RID: u32 = 0x100;

fn read(port: u32, field: Field) -> Option<u8> {
    let mut rx = [0u8; IPC_PAYLOAD_MAX];
    let r = call_within(port, OP_GET, field as u32, KIND_U8, &mut rx, READ_MS)?;
    let ours = r.header.kind == KIND_U8 && r.header.field == field as u32;
    r.payload.first().copied().filter(|_| ours)
}

/// Before the shell measures the screen and draws its first frame, which may
/// be the lock screen: the kept displays put back as soon as the store has
/// them, so somebody who needs the magnifier or a filter has it where the
/// passphrase is typed. Bounded (state/display_start.rs); a store slower than
/// that is followed on the ticks, which run while the screen is locked too.
/// What was sent, for the ticks to go on from.
pub fn at_start(compositor_port: u32) -> Replay {
    let (mut told, mut policy_port, mut rid) = (Replay::default(), 0u32, FIRST_RID);
    let begun = mk_uptime_ms();
    loop {
        let ready = match clock_24h(&mut policy_port) {
            Read::Absent => None,
            Read::Silent | Read::Answered(None) => Some(false),
            Read::Answered(Some(_)) => Some(true),
        };
        match step(ready, mk_uptime_ms().saturating_sub(begun)) {
            Step::Wait(ms) => {
                let _ = mk_idle_ms(ms);
            }
            Step::Replay => {
                send((policy_port, compositor_port), &mut told, &mut rid);
                return told;
            }
            Step::GoOn => return told,
        }
    }
}

pub fn replay(ctx: &mut Context) {
    let ports = (ctx.ports.policy_port, ctx.ports.compositor_port);
    send(ports, &mut ctx.readings.displays, &mut ctx.next_request_id);
}

fn send((policy, compositor): (u32, u32), told: &mut Replay, rid: &mut u32) {
    let Some(pid) = lookup_pid(COMPOSITOR) else { return };
    told.compositor(pid);
    for (i, &field) in FIELDS.iter().enumerate() {
        let Some(v) = told.due(i, read(policy, field)) else { continue };
        let shell_op = match i {
            0 => OP_DISPLAY_LAYOUT,
            1..=4 => OP_DISPLAY_SCALE,
            _ => OP_ACCESSIBILITY,
        };
        let (Some((b, len)), Some((op, _))) = (body(i, v), relayed(shell_op)) else { continue };
        let id = *rid;
        *rid = id.wrapping_add(1).max(1);
        if call_boot(compositor, op, id, &b[..len]).is_ok_and(final_answer) {
            told.told(i, v);
        }
    }
}

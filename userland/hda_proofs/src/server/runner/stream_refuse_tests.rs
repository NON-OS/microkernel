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
//! Naming the machine's audio when it cannot play.
//! A start that fails: a stream descriptor that never takes its reset, or
//! a codec that stops answering once the engine is set up. Either way the
//! request is refused, the stream is not taken as running, the engine is
//! stopped and the outputs are closed again.

use super::serving::{answer, ask, playing, tx, Playing};
use crate::constants::{AMP_MUTE, AMP_OUT_UNMUTE, SDCTL_RUN, SDCTL_SRST, SD_CTL};
use crate::model::live;
use crate::proofs::program_sim::{amp, at};
use crate::protocol::{E_INVAL, OP_STREAM_START};
use crate::server::handlers::stream::handle_stream_start;

fn runs(p: &Playing) -> bool {
    p.b.sim.bar.wrote8((p.d.stream_off + SD_CTL) as usize) & SDCTL_RUN != 0
}

/// Start the stream once; whether the start said it runs.
fn start(p: &mut Playing, running: &mut bool) -> i32 {
    handle_stream_start(&mut p.d, &ask(OP_STREAM_START, 0), &mut tx(), running);
    answer(OP_STREAM_START).0
}

#[test]
fn a_descriptor_that_never_takes_its_reset_starts_nothing() {
    // The model is a thread and can miss the driver's read of SRST; a run
    // it missed proves nothing, so it is run again.
    for _ in 0..20 {
        let mut p = playing();
        let ctl = (p.d.stream_off + SD_CTL) as usize;
        let _refuses = live(&p.b.sim.bar, move |b| {
            b.present8(ctl, b.wrote8(ctl) & !SDCTL_SRST);
            std::thread::yield_now();
        });
        let mut running = false;
        if start(&mut p, &mut running) == E_INVAL {
            assert!(!running && !runs(&p), "a refused start left the stream running");
            return;
        }
    }
    panic!("in 20 runs the driver never saw the reset refused");
}

#[test]
fn a_codec_that_stops_answering_leaves_the_engine_stopped_and_outputs_closed() {
    let mut p = playing();
    // No codec answers address 9: every verb the start sends times out.
    p.d.codec.cad = 9;
    let from = p.b.sim.sent().len();
    let mut running = false;
    assert_eq!(start(&mut p, &mut running), E_INVAL);
    assert!(!running && !runs(&p), "the engine runs with its outputs shut");
    let sent = &p.b.sim.sent()[from..];
    let open = at(sent, amp(0x14, AMP_OUT_UNMUTE) | 9 << 28);
    let closed = at(&sent[open..], amp(0x14, AMP_OUT_UNMUTE | AMP_MUTE) | 9 << 28);
    assert!(closed > 0, "the outputs were not closed after the open failed");
}

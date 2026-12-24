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

//! Any bytes as what befalls a bound stick, one byte an event, through the
//! shipping server on the scripted stick: the kernel's writes, flushes and
//! reads, a write error, the stick pulled out part way through a request,
//! plugged back in, and passes with no request. A model keeps the writes
//! done since the last flush done; a stick pulled out while it held any lost
//! them. Once one is lost, no write or flush is answered done again, so no
//! file written before the pull reads as saved after it; and serving never
//! ends for writes not flushed when none were done since a flush.

#![no_main]

use libfuzzer_sys::fuzz_target;
use usb_msc_proofs::answers::{fails, OK};
use usb_msc_proofs::fixture::{one_sector, ready_unit};
use usb_msc_proofs::protocol::{OP_BLK_FLUSH, OP_BLK_READ, OP_BLK_WRITE};
use usb_msc_proofs::scan::report::Stage;
use usb_msc_proofs::scan::Medium;
use usb_msc_proofs::server::serve::Server;
use usb_msc_proofs::serving::{ask, idle};
use usb_msc_proofs::sticks::{held, plug};
use usb_msc_proofs::xhci::setup;

/// Events an input runs at most, so one input stays quick.
const EVENTS: usize = 96;

#[derive(Default)]
struct Model {
    /// A write done since the last flush done.
    unflushed: bool,
    /// Pulled out with one: what the stick holds may not be what was written.
    lost: bool,
    /// Out of its port now.
    out: bool,
}

/// The kernel's request of `op`, the stick answering a good status.
fn request(server: &mut Server, op: u16, model: &mut Model) {
    setup(|d| d.answers = [OK].into_iter().collect());
    let status = send(server, op);
    see(server, op, status, model);
}

fn send(server: &mut Server, op: u16) -> i32 {
    let mut body = Vec::new();
    if op != OP_BLK_FLUSH {
        body = one_sector(7);
    }
    if op == OP_BLK_WRITE {
        body.extend_from_slice(&[0xAA; 512]);
    }
    ask(server, 0, op, &body).status
}

fn see(server: &Server, op: u16, status: i32, model: &mut Model) {
    if model.lost && matches!(op, OP_BLK_WRITE | OP_BLK_FLUSH) {
        assert_ne!(status, 0, "op {op:#x} done on a stick that lost its writes");
    }
    match (op, status) {
        (OP_BLK_WRITE, 0) => model.unflushed = true,
        (OP_BLK_FLUSH, 0) => model.unflushed = false,
        _ => {}
    }
    if server.scanner.report.stage == Stage::Unflushed {
        assert!(model.unflushed, "served no more for writes not flushed, with none");
    }
}

fn op_of(b: u8) -> u16 {
    [OP_BLK_WRITE, OP_BLK_FLUSH, OP_BLK_READ][usize::from(b % 3)]
}

fuzz_target!(|data: &[u8]| {
    let mut server = held(1000);
    let mut model = Model::default();
    for &b in data.iter().take(EVENTS) {
        let arg = b >> 3;
        match b & 7 {
            0 | 1 => request(&mut server, OP_BLK_WRITE, &mut model),
            2 => request(&mut server, OP_BLK_FLUSH, &mut model),
            3 => request(&mut server, OP_BLK_READ, &mut model),
            4 if !model.out => {
                // Out after `arg % 3` more calls of the request.
                let op = op_of(arg / 3);
                setup(|d| (d.ports.clear(), d.pull_after = Some(u32::from(arg % 3))));
                setup(|d| d.answers = [OK].into_iter().collect());
                let status = send(&mut server, op);
                see(&server, op, status, &mut model);
                (model.out, model.lost) = (true, model.lost || model.unflushed);
            }
            5 if model.out => {
                // Driver.xhci0 fails the old slot; a request sees it first.
                if matches!(server.scanner.medium, Medium::Ready(_)) {
                    request(&mut server, OP_BLK_READ, &mut model);
                }
                plug(ready_unit(1000));
                model.out = false;
                for _ in 0..u32::from(arg) * 8 {
                    idle(&mut server);
                }
            }
            6 => {
                for _ in 0..arg {
                    idle(&mut server);
                }
            }
            7 => {
                setup(|d| d.answers = fails(0x03, 0x0C).into_iter().collect());
                let op = op_of(arg);
                let status = send(&mut server, op);
                see(&server, op, status, &mut model);
            }
            _ => {}
        }
    }
});

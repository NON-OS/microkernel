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

//! The walk over every controller discovery found and every port on it.

use alloc::vec::Vec;

use super::late::Late;
use super::open::{open, Opened};
use super::probe::probe;
use super::say_port::say_port;
use super::say_skipped::say_skipped;
use super::walked::{Probed, Walk};
use crate::choose::Candidate;
use crate::discover::Found;
use crate::engine::{init_port, may_be_disk};
use crate::error::{reason, AhciError};
use crate::log::Line;

/// Open every controller in `found` and try every implemented port on each
/// whose signature names no other device kind. The port's own COMRESET
/// decides whether a disk is there: after the staggered spin-up a port's
/// link state read before it is no guide. init_port keeps only an ATA disk.
/// The probe sectors of each disk are read. `Candidate::controller` is the
/// controller's index in `opened`. The ports that held something but had not
/// come up are handed back, to be asked again before a disk without NONOS is
/// chosen (late.rs).
pub(super) fn walk(found: &[Found]) -> (Walk, Vec<Late>) {
    let mut w =
        Walk { opened: Vec::new(), probed: Vec::new(), first_error: None, first_port_error: None };
    let mut late = Vec::new();
    for dev in found {
        let ctl = match open(*dev) {
            Ok(ctl) => ctl,
            Err(e) => {
                Line::new().text(b"controller not opened: ").text(reason(e).as_bytes()).send();
                w.first_error.get_or_insert(e);
                continue;
            }
        };
        let controller = w.opened.len();
        for p in ctl.ports.iter().filter(|p| p.implemented == 1) {
            if !may_be_disk(p.sig) {
                say_skipped(p.index, p.sig);
                continue;
            }
            let at = Late { device_id: dev.device_id, controller, port: p.index };
            if let Some(e) = port_up(&mut w.probed, &ctl, at) {
                w.first_port_error.get_or_insert(e);
                late.push(at);
            }
        }
        w.opened.push(ctl);
    }
    (w, late)
}

/// Bring port `at` of `ctl` up and probe it into `probed`. The error of a
/// port that held something but did not come up; an empty port is none.
pub(super) fn port_up(probed: &mut Vec<Probed>, ctl: &Opened, at: Late) -> Option<AhciError> {
    let (controller, index) = (at.controller, at.port);
    let up = init_port(at.device_id, ctl.epoch, ctl.regs, ctl.info.cap, index);
    say_port(ctl.regs, index, &up);
    let mut port = match up {
        Ok(port) => port,
        Err(AhciError::NoDisk) => return None,
        Err(e) => return Some(e),
    };
    let (store, plan) = probe(&mut port, ctl.regs);
    let cand = Candidate { controller, port: index, store, plan };
    probed.push(Probed { port, cand });
    None
}

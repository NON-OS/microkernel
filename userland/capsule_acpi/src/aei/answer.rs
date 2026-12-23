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

//! GPIO_EVENT's request read and the answer to a signal, apart from the
//! AML and the clock, so both can be held on a host.

use crate::server::protocol::{EIO, ENOENT};
use alloc::vec::Vec;
use nonos_aml::aei::{AeiError, Ran};

const LIST: u8 = 0;
const SIGNAL: u8 = 1;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ask {
    List,
    Signal(u16),
}

/// The verb and the controller's device id; None for a request too short.
pub fn head(req: &[u8]) -> Option<(u8, u64)> {
    let (Some(&verb), Some(id)) = (req.get(1), req.get(2..10)) else { return None };
    Some((verb, u64::from_le_bytes(id.try_into().unwrap_or([0; 8]))))
}

/// What `verb` asks; None for another verb, or a SIGNAL without its pin.
pub fn ask(verb: u8, req: &[u8]) -> Option<Ask> {
    let pin = req.get(10..12).map(|p| u16::from_le_bytes([p[0], p[1]]));
    match (verb, pin) {
        (LIST, _) => Some(Ask::List),
        (SIGNAL, Some(pin)) => Some(Ask::Signal(pin)),
        _ => None,
    }
}

/// The reply to a signal: what ran, 1 _Exx, 2 _Lxx, 3 _EVT; ENOENT for a
/// pin _AEI does not list; EIO when there is no method or it failed.
pub fn answer(r: Result<Ran, AeiError>) -> (i32, Vec<u8>) {
    match r {
        Ok(Ran::Edge) => (0, [1].to_vec()),
        Ok(Ran::Level) => (0, [2].to_vec()),
        Ok(Ran::Evt) => (0, [3].to_vec()),
        Err(AeiError::NotListed) => (ENOENT, Vec::new()),
        Err(AeiError::NoMethod | AeiError::Fault(_)) => (EIO, Vec::new()),
    }
}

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

//! Whether an i8042 answers at the ports the broker lists. A bus with
//! nothing on it floats: every status and data read is 0xFF, the output
//! buffer never empties, and the port is absent. A controller whose output
//! buffer still fills (an embedded controller streaming, or slow to settle
//! just after power-on) is there, and the bring-up drains it. The ports are
//! looked at again a few times, apart, before a floating bus is called
//! absent, so a controller that reads 0xFF for a moment is not lost for the
//! session.

use super::claim::claim;
use super::pio::grant as pio_grant;
use crate::constants::{DATA_OFFSET, STATUS_OFFSET, STATUS_OUTPUT_FULL};
use crate::discover::Found;
use nonos_libc::{mk_device_release, mk_idle_ms, slice::into::pio_read_into};

/// Looks at the ports before a floating bus is called absent, and the wait
/// between two.
const LOOKS: u32 = 5;
const APART_MS: u64 = 200;
/// Bytes read in one look before the output buffer is judged by them.
const SAMPLE: usize = 16;
const FLOAT: u8 = 0xFF;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Look {
    /// The output buffer emptied, or the ports could not be read as one.
    Answers,
    /// The output buffer stayed full with bytes a controller sends.
    Streams,
    /// Every status and data byte read 0xFF.
    Floats,
}

/// A look judged by the (status, data) pairs read while the output buffer
/// stayed full; None when it emptied.
fn judge(full: Option<&[(u8, u8)]>) -> Look {
    match full {
        None => Look::Answers,
        Some(pairs) if pairs.iter().all(|&(s, d)| s == FLOAT && d == FLOAT) => Look::Floats,
        Some(_) => Look::Streams,
    }
}

pub fn controller_answers(dev: Found) -> bool {
    for look in 0..LOOKS {
        if look > 0 {
            let _ = mk_idle_ms(APART_MS);
        }
        if look_once(dev) != Look::Floats {
            return true;
        }
    }
    false
}

fn look_once(dev: Found) -> Look {
    let Ok(epoch) = claim(dev.device_id) else {
        return Look::Answers;
    };
    // A refused grant has already given the claim back.
    let Ok(pio) = pio_grant(dev.device_id, epoch) else {
        return Look::Answers;
    };
    let look = judge(sample(pio.grant_id).as_deref());
    let _ = mk_device_release(dev.device_id);
    look
}

/// The pairs read while the output buffer stayed full, SAMPLE of them; None
/// once it empties or a read is refused.
fn sample(grant_id: u64) -> Option<alloc::vec::Vec<(u8, u8)>> {
    let mut pairs = alloc::vec::Vec::with_capacity(SAMPLE);
    for _ in 0..SAMPLE {
        let (mut status, mut data) = (0u32, 0u32);
        if pio_read_into(grant_id, STATUS_OFFSET, 1, &mut status) < 0 {
            return None;
        }
        if status as u8 & STATUS_OUTPUT_FULL == 0 {
            return None;
        }
        if pio_read_into(grant_id, DATA_OFFSET, 1, &mut data) < 0 {
            return None;
        }
        pairs.push((status as u8, data as u8));
    }
    Some(pairs)
}

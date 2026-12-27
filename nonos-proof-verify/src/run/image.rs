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

//! Measure an image and check its trailer against the supplied root.

use nonos_attest_path::Kind;

use super::{outcome, Mode, Reader};
use crate::check::check_v4;
use crate::measure::{authenticode_of, blake3_of, Slot};
use crate::report::{Outcome, Subject};
use crate::slot::opens;

/// The slot an image fills, measured the way its gate measures it.
/// A whole `kernel.bin`, as it sits on the boot medium, cut by its footer as
/// the loader cuts it: the kernel bytes are measured and the trailer is
/// checked. A file without a footer is taken as it is.
fn kernel_bytes(b: &[u8]) -> &[u8] {
    nonos_boot_check::image::cut(b).map_or(b, |c| c.kernel)
}

fn kernel_trailer(b: &[u8]) -> &[u8] {
    nonos_boot_check::image::cut(b).map_or(b, |c| c.trailer)
}

pub(super) fn measure(read: Reader, mode: &Mode) -> Result<Slot, String> {
    match mode {
        Mode::Capsule { image, caps } => Ok(Slot::Capsule(blake3_of(&read(image)?), *caps)),
        Mode::Kernel { image } => Ok(Slot::Kernel(blake3_of(kernel_bytes(&read(image)?)))),
        Mode::Bootloader { image } => {
            let bytes = read(image)?;
            Ok(Slot::Bootloader(authenticode_of(&bytes).map_err(|e| format!("{image}: {e}"))?))
        }
        Mode::Transcript { .. } => Err("no image in transcript mode".into()),
    }
}

pub(super) fn direct(
    read: Reader,
    root: &[u8; 32],
    mode: &Mode,
    slot: &Result<Slot, String>,
    t: &str,
    allow_dev: bool,
) -> Subject {
    let mut s = Subject::new(t);
    s.image = match mode {
        Mode::Capsule { image, .. } | Mode::Kernel { image } | Mode::Bootloader { image } => {
            Some(image.clone())
        }
        Mode::Transcript { .. } => None,
    };
    s.kind = Some(match mode {
        Mode::Capsule { .. } => Kind::Capsule,
        Mode::Kernel { .. } => Kind::Kernel,
        _ => Kind::Bootloader,
    });
    if let Mode::Capsule { caps, .. } = mode {
        s.caps = Some(*caps);
    }
    let slot = match slot {
        Ok(slot) => slot,
        Err(e) => {
            s.outcome = Outcome::CouldNotCheck(e.clone());
            return s;
        }
    };
    match read(t) {
        Err(e) => {
            s.measurement = Some(*slot.measurement());
            s.outcome = Outcome::CouldNotCheck(e);
            s
        }
        Ok(bytes) => {
            let bytes = match mode {
                Mode::Kernel { .. } => kernel_trailer(&bytes),
                _ => &bytes[..],
            };
            Subject { image: s.image, ..against(root, slot, t, bytes, allow_dev) }
        }
    }
}

/// Check the trailer bytes against a slot measured from its image, under
/// `root`: the check behind `capsule`, `kernel` and `bootloader`, here and in
/// the browser build.
pub fn against(
    root: &[u8; 32],
    slot: &Slot,
    label: &str,
    bytes: &[u8],
    allow_dev: bool,
) -> Subject {
    let mut s = Subject::new(label);
    s.kind = Some(slot.kind());
    s.caps = slot.caps();
    s.measurement = Some(*slot.measurement());
    s.slot = opens(bytes).map(|o| o.index);
    s.outcome = outcome(check_v4(root, slot.kind(), &slot.context(), bytes, allow_dev));
    s
}

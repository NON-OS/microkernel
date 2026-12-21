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

//! The bounds of a call staged in frames (ADR 0004, bounds page), each a pure
//! function of `usable`, the frames of RAM, and constants. No kernel types:
//! `kernel_proofs` mounts this file.

pub(crate) const PAGE_BYTES: usize = 4096;
/// The image a broker call stages at most.
pub(crate) const IMAGE_BYTES_MAX: usize = 256 * 1024 * 1024;
pub(crate) const IMAGE_PAGES_MAX: usize = IMAGE_BYTES_MAX / PAGE_BYTES;
/// The image a spawn or open call stages at most, `ELF_MAX` of today.
pub(crate) const OPEN_BYTES_MAX: usize = 16 * 1024 * 1024;
/// Entries of the books: one per call in flight.
pub(crate) const STAGE_ENTRIES: usize = 64;
/// Stages a second for each class of one account.
pub(crate) const STAGE_RATE: u32 = 8;
/// Times a call asks for the search gate of its class before EAGAIN.
pub(crate) const GATE_TRIES: u32 = 8;

/// Who a staged call is charged to, read from the caps of that program.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Class {
    /// A load the installer makes for a launcher, a holder of `SpawnWindow`.
    Broker,
    /// `ProcessSpawn` and not `SpawnWindow`.
    Spawn,
    /// Neither.
    Open,
}

impl Class {
    /// The slot of the class in the counts of the books and of an account.
    pub(crate) const fn index(self) -> usize {
        match self {
            Class::Broker => 0,
            Class::Spawn => 1,
            Class::Open => 2,
        }
    }

    pub(crate) const fn image_max(self) -> usize {
        match self {
            Class::Broker => IMAGE_BYTES_MAX,
            Class::Spawn | Class::Open => OPEN_BYTES_MAX,
        }
    }

    /// Entries of the class in the books, and those one account may hold.
    pub(crate) const fn entries(self) -> (usize, usize) {
        match self {
            Class::Broker => (4, 4),
            Class::Spawn => (52, 8),
            Class::Open => (8, 2),
        }
    }
}

const _: () = assert!(
    Class::Broker.entries().0 + Class::Spawn.entries().0 + Class::Open.entries().0 == STAGE_ENTRIES
);

/// Frames of one run, 1 to `IMAGE_PAGES_MAX`: a run stays within the broker bound.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Pages(usize);

impl Pages {
    pub(crate) fn new(n: usize) -> Option<Pages> {
        (n != 0 && n <= IMAGE_PAGES_MAX).then_some(Pages(n))
    }

    /// The frames of an image of `len` bytes; `None` if empty or past `class`.
    pub(crate) fn of_image(class: Class, len: usize) -> Option<Pages> {
        (len <= class.image_max()).then(|| len.div_ceil(PAGE_BYTES)).and_then(Pages::new)
    }

    pub(crate) const fn get(self) -> usize {
        self.0
    }
}

/// Frames staged by all calls at once: at most an eighth of RAM.
pub(crate) fn stage_total(usable: usize) -> usize {
    (usable / 8).min(131_072)
}

/// Frames staged by one account at once, `Live` and `Dying` together.
pub(crate) fn stage_group(usable: usize) -> usize {
    (stage_total(usable) / 2).min(65_536)
}

/// Frames of the share of `class`, carved out of `stage_total`.
pub(crate) fn share(class: Class, usable: usize) -> usize {
    let broker = stage_group(usable).min(IMAGE_PAGES_MAX);
    let open = (stage_total(usable) / 4).min(8_192);
    match class {
        Class::Broker => broker,
        Class::Open => open,
        Class::Spawn => {
            stage_total(usable).checked_sub(broker).and_then(|r| r.checked_sub(open)).unwrap_or(0)
        }
    }
}

/// Frames of `class` one account may hold: half the open share, or `stage_group`.
pub(crate) fn account_frames(class: Class, usable: usize) -> usize {
    match class {
        Class::Open => share(Class::Open, usable) / 2,
        Class::Broker | Class::Spawn => stage_group(usable),
    }
}

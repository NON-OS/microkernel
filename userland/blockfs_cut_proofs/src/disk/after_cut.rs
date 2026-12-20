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

//! The disk a power cut leaves. Every request before the last flush ahead
//! of the cut is on the platter. A write after that flush sat in the drive
//! cache, which may have written any of its sectors in any order or none:
//! each sector is kept or lost by the seed. A torn cut also leaves one kept
//! sector half written, which a drive that writes sectors whole never does;
//! it is asked for apart, so the two models are counted apart.

use std::collections::HashMap;

use super::mix::Mix;
use super::record::{Event, Sector, SECTOR};

#[derive(Clone, Copy, Debug)]
pub struct Cut {
    /// How many recorded requests had been sent when the power went.
    pub at: usize,
    pub seed: u64,
    pub torn: bool,
}

pub fn after_cut(base: &HashMap<u64, Sector>, events: &[Event], cut: Cut) -> HashMap<u64, Sector> {
    let sent = &events[..cut.at.min(events.len())];
    let durable = sent.iter().rposition(|e| matches!(e, Event::Flush)).map_or(0, |f| f + 1);
    let mut image = base.clone();
    for e in &sent[..durable] {
        apply(&mut image, e);
    }
    let mut mix = Mix::new(cut.seed);
    let mut kept = Vec::new();
    for e in &sent[durable..] {
        if let Event::Write { lba, sectors } = e {
            for (i, s) in sectors.iter().enumerate() {
                if mix.below(2) == 1 {
                    let at = lba + i as u64;
                    kept.push((at, image.get(&at).copied().unwrap_or([0; SECTOR])));
                    image.insert(at, *s);
                }
            }
        }
    }
    if cut.torn && !kept.is_empty() {
        let (at, before) = kept[mix.below(kept.len() as u64) as usize];
        if let Some(s) = image.get_mut(&at) {
            s[SECTOR / 2..].copy_from_slice(&before[SECTOR / 2..]);
        }
    }
    image
}

fn apply(image: &mut HashMap<u64, Sector>, e: &Event) {
    if let Event::Write { lba, sectors } = e {
        for (i, s) in sectors.iter().enumerate() {
            image.insert(lba + i as u64, *s);
        }
    }
}

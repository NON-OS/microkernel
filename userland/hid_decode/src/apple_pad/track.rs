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

//! From reports to samples: which finger the sample is about, and which
//! contacts are palms, both carried from report to report by contact id.
//!
//! The pad names its contacts. AsahiLinux/linux at 8488d50bbc52,
//! drivers/hid/hid-magicmouse.c, struct tp_finger: the first byte is the
//! contact id, constant while the contact lasts. So no contact is matched
//! by position here. Linux itself does match by position and never reads
//! that byte, so the id has not been relied on before.

use super::finger::Finger;
use super::palm::is_palm;
use super::report::Report;
use super::sample::Sample;
use super::surface::Surface;

/// One flag for each value an id can have.
type Ids = [bool; 256];

#[derive(Clone, Debug)]
pub struct Tracker {
    surface: Surface,
    followed: Option<u8>,
    palms: Ids,
}

impl Tracker {
    pub fn new(surface: Surface) -> Self {
        Self { surface, followed: None, palms: [false; 256] }
    }

    /// The sample of one report. It stays on one finger until that finger
    /// lifts or proves a palm, whatever order the reports list them in. A
    /// contact once a palm is one until it lifts. A palm beside a finger is
    /// left out; palms alone give a sample without confidence.
    pub fn step(&mut self, report: &Report) -> Sample {
        let mut palms = [false; 256];
        for f in report.down() {
            let id = usize::from(f.id);
            palms[id] = self.palms[id] || is_palm(f);
        }
        self.palms = palms;
        let fingers = || report.down().filter(|f| !palms[usize::from(f.id)]);
        let lead = fingers().find(|f| Some(f.id) == self.followed).or_else(|| fingers().next());
        self.followed = lead.map(|f| f.id);
        match lead {
            Some(f) => self.sample(report, Some(f), fingers().count(), true),
            None => {
                let palm = report.down().next();
                self.sample(report, palm, report.down().count(), palm.is_none())
            }
        }
    }

    /// Fingers down in `report`, the last one given to `step`: neither palms
    /// nor thumbs, as one often rests on the pad while another finger presses.
    pub fn fingers(&self, report: &Report) -> usize {
        report.down().filter(|f| !self.palms[usize::from(f.id)] && !f.thumb()).count()
    }

    fn sample(&self, r: &Report, at: Option<&Finger>, n: usize, confidence: bool) -> Sample {
        let (x, y) = at.map_or((0, 0), |f| self.surface.place(f));
        let (x_max, y_max) = self.surface.span();
        Sample {
            x,
            y,
            x_max: x_max as i32,
            y_max: y_max as i32,
            tip: at.is_some(),
            contacts: n as u32,
            contact_id: at.map(|f| u32::from(f.id)),
            button: r.button,
            confidence,
        }
    }
}

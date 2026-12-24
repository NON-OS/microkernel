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

//! The ACPI service's words for an S3 whose firmware calls failed: one
//! line each, in words, saying that the sequence went on; nothing said when
//! nothing failed.

use crate::s3_words::{pts, wak};
use nonos_aml::exec::{Fault, FaultKind};
use nonos_aml::suspend::Waking;

fn text(l: &[u8]) -> String {
    String::from_utf8_lossy(l).into_owned()
}

#[test]
fn a_failed_pts_is_said_with_what_followed() {
    let l = text(pts(&Some(Err(Fault::new(FaultKind::Region, 0, 0)))).expect("said"));
    assert!(l.contains("_PTS") && l.contains("went on") && l.contains("way back"), "{l}");
    assert_eq!(pts(&Some(Ok(()))), None);
    assert_eq!(pts(&None), None);
}

#[test]
fn each_failed_wake_has_its_words_and_a_fine_one_none() {
    for (w, said) in
        [(Waking::Faulted, "_WAK"), (Waking::NoPower, "want of power"), (Waking::TooHot, "too hot")]
    {
        let l = text(wak(w).expect("said"));
        assert!(l.starts_with("S3: the firmware ") && l.contains(said), "{l}");
        assert!(l.len() + "[ACPI] ".len() < 256, "{l}");
    }
    assert_eq!(wak(Waking::Fine), None);
    assert_eq!(wak(Waking::Absent), None);
}

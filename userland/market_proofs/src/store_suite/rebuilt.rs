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
//! The card on the release being rebuilt elsewhere: nothing for a release
//! with no anchor, good news only when the registry says reproduced, and
//! the gates asked again while the market has not read it.

use nonos_market_proto::Rebuilt;

use crate::store::fill_order::{recheck, RECHECKS, RECHECK_MS};
use crate::store::listing::Listing;
use crate::store::rebuilt::{said, NOT_REPRODUCED, REPRODUCED, UNREAD, WITHDRAWN};

#[test]
fn the_card_says_only_what_the_registry_said() {
    assert_eq!(said(None), None, "not asked");
    assert_eq!(said(Some(Rebuilt::NoAnchor)), None);
    assert_eq!(said(Some(Rebuilt::Reproduced)), Some((REPRODUCED, true)));
    assert_eq!(said(Some(Rebuilt::NotReproduced)), Some((NOT_REPRODUCED, false)));
    assert_eq!(said(Some(Rebuilt::Unread)), Some((UNREAD, false)));
    assert_eq!(said(Some(Rebuilt::Withdrawn)), Some((WITHDRAWN, false)));
    assert!(WITHDRAWN.contains("jury") && WITHDRAWN.contains("not installed"));
    assert!(!UNREAD.contains("bytes") && REPRODUCED.contains("these exact bytes"));
}

#[test]
fn an_unread_rebuild_is_asked_again_at_most_rechecks_times() {
    let mut l = Listing::new(b"community.x".to_vec(), [0; 32], b"X".to_vec(), false);
    l.known.rebuilt = Some(Rebuilt::Unread);
    for n in 1..=RECHECKS {
        recheck(&mut l.known, 0);
        assert_eq!((l.known.recheck_at, l.known.rechecks), (Some(RECHECK_MS), n));
    }
    recheck(&mut l.known, 0);
    assert_eq!(l.known.recheck_at, None, "past the cap");
    for read in [Rebuilt::Reproduced, Rebuilt::NotReproduced, Rebuilt::NoAnchor, Rebuilt::Withdrawn]
    {
        l.known.rechecks = 0;
        l.known.rebuilt = Some(read);
        recheck(&mut l.known, 0);
        assert_eq!(l.known.recheck_at, None, "{read:?} is read");
    }
}

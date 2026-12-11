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
//! The text size every app takes from the policy store (app_skeleton
//! runner/text_follow.rs): a new size is a change and sets the factor, the
//! same size again or a store that does not answer changes nothing, and a
//! step the table does not have leaves the size as it was. One test, since
//! the factor is per process.

use nonos_app_skeleton::runner::text_follow::take;
use nonos_toolkit::ttf::text_scale::{scale, scale_of, ONE};

#[test]
fn the_store_s_text_size_sets_the_factor_every_string_is_drawn_at() {
    assert_eq!(scale(), ONE, "the store's default size draws as it always has");
    assert!(take(Some(3)), "a larger size is a change");
    assert_eq!(scale(), scale_of(3));
    assert!(!take(Some(3)), "the same answer again changes nothing");
    assert!(!take(None), "a store that does not answer changes nothing");
    assert!(!take(Some(200)), "a step the table does not have changes nothing");
    assert_eq!(scale(), scale_of(3));
    assert!(take(Some(1)));
    assert_eq!(scale(), ONE);
}

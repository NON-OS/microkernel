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
//! The steps of `nonos dev publish` with a quote (ADR 0003), held to the
//! A listing the market took but could not write to the disk is answered
//! EIO, and the Terminal says it is listed for this boot only. Before, the
//! market logged the failed write and answered 0, so the developer was told
//! it was published, and the listing was gone after a restart.

extern crate alloc;

#[path = "../../capsule_terminal/src/command/builtin/dev/publish_said.rs"]
mod publish_said;

use publish_said::{said, HELD_THIS_BOOT};

const HANDLER: &str = include_str!("../../capsule_market/src/server/handlers/publish_local.rs");
const SAVE: &str = include_str!("../../capsule_market/src/local_keep/save.rs");
const JOB: &str = include_str!("../../capsule_terminal/src/command/builtin/dev/publish_job.rs");
const IMPORT: &str = include_str!("../../capsule_terminal/src/command/builtin/dev/import.rs");

#[test]
fn a_listing_not_kept_on_the_disk_is_said_to_hold_this_boot_only() {
    assert_eq!(said("published x", true), "published x");
    let held = said("published x", false);
    assert!(held.starts_with("published x"), "still says it was listed");
    assert!(held.ends_with("listed for this boot only"));
    assert_eq!(HELD_THIS_BOOT, -5, "the market's EIO");
}

#[test]
fn the_market_answers_whether_the_listing_reached_the_disk() {
    assert!(SAVE.contains("pub fn save_listing(id: &str, blob: &[u8]) -> bool"));
    assert!(
        HANDLER.contains("kept_status(id.is_none_or(|id| save_listing(&id, body)), E_IO)"),
        "a write that missed the disk is EIO, never 0"
    );
}

#[test]
fn publish_and_import_both_read_the_markets_eio() {
    for src in [JOB, IMPORT] {
        let held = src.find("Status(HELD_THIS_BOOT))) => false").expect("EIO is listed, not kept");
        let other = src.find("Err(why) =>").expect("any other refusal");
        assert!(held < other, "read before the refusals");
        assert!(src.contains("said(&line, kept)"), "the line says whether it was kept");
    }
}

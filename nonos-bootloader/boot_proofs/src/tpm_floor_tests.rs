// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! Each answer of the TPM and each profile: who goes on, and in what words.

use crate::menu::types::SecurityMode::{self, *};
use crate::refusal::advice::advice;
use crate::security::anti_rollback::TpmFloor::{self, *};
use crate::security::anti_rollback::{floor_rule, Floor};

const NONE: [TpmFloor; 7] = [Absent, NoKey, NotStarted, Silent, Taken, Broken, BaseDeleted];
const EVERY_MODE: [SecurityMode; 6] =
    [Development, Standard, Hardened, SafeMode, NetworkIsolated, Recovery];
const SHADOWS: [Option<u64>; 3] = [None, Some(0), Some(4)];

fn goes_on(floor: TpmFloor, mode: SecurityMode, shadow: Option<u64>) -> bool {
    match floor.for_rule(mode.requires_signature(), mode == Recovery, shadow) {
        Ok(given) => {
            assert_eq!(given, None, "{floor:?}: no floor is made up");
            floor_rule(given, shadow, mode.requires_tpm()) != Floor::Refuse
        }
        Err(why) => {
            assert_eq!(why, floor.words(shadow));
            false
        }
    }
}

#[test]
fn a_floor_that_may_be_lost_stops_every_signed_profile_but_recovery() {
    for (mode, shadow) in EVERY_MODE.into_iter().flat_map(|m| SHADOWS.map(|s| (m, s))) {
        for floor in [Taken, Broken] {
            let want = matches!(mode, Development | Recovery);
            assert_eq!(goes_on(floor, mode, shadow), want, "{mode:?} {floor:?}");
        }
        assert_eq!(goes_on(BaseDeleted, mode, shadow), mode == Development, "{mode:?}");
        for floor in [Absent, NoKey, NotStarted] {
            assert_eq!(goes_on(floor, mode, shadow), !mode.requires_tpm(), "{mode:?} {floor:?}");
        }
        assert_eq!(Read(3).for_rule(mode.requires_signature(), false, shadow), Ok(Some(3)));
    }
}

#[test]
fn a_silent_tpm_stops_where_a_floor_ran_or_the_entry_needs_one() {
    for mode in EVERY_MODE {
        assert_eq!(goes_on(Silent, mode, None), !mode.requires_tpm(), "{mode:?}");
        let with = matches!(mode, Development | Recovery);
        assert_eq!(goes_on(Silent, mode, Some(0)), with, "{mode:?}");
        assert_eq!(goes_on(Silent, mode, Some(4)), with, "{mode:?}");
    }
}

fn said(floor: TpmFloor, shadow: Option<u64>) -> String {
    let w = floor.words(shadow);
    assert!(!w.log.is_empty() && !w.panel.is_empty() && !w.stop.is_empty());
    let card = advice(w.stop.as_bytes(), false);
    assert_ne!(card.title, b"Boot stopped", "{floor:?}");
    let card = [card.title, card.what, card.remedy].map(String::from_utf8_lossy).join(" ");
    format!("{} {} {} {card}", w.log, String::from_utf8_lossy(w.panel), w.stop)
}

#[test]
fn each_state_is_said_as_what_it_is() {
    for (floor, shadow) in NONE.into_iter().flat_map(|f| SHADOWS.map(|s| (f, s))) {
        let w = floor.words(shadow);
        assert_eq!(w.log.contains("no TPM"), floor == Absent, "{}", w.log);
        let all = said(floor, shadow);
        assert_eq!(all.contains("without the release key"), floor == NoKey, "{all}");
        assert_eq!(all.contains("another release key"), floor == Taken, "{all}");
        if floor == Silent {
            assert!(!all.contains("record"), "none may ever have been there: {all}");
        }
        let disk = floor == BaseDeleted && shadow == Some(4);
        assert_eq!(all.contains("on the disk"), disk, "{shadow:?}: {all}");
    }
}

/// A clear ends the keys of every system on the machine.
#[test]
fn no_card_says_to_clear_the_tpm_without_the_keys_to_have_ready() {
    for floor in [Taken, Broken, BaseDeleted] {
        for shadow in SHADOWS {
            let all = said(floor, shadow).to_lowercase();
            for word in ["clear the tpm", "recovery words", "any other system", "bitlocker"] {
                assert!(all.contains(word), "{floor:?}: {word}");
            }
        }
    }
    assert!(!said(Silent, None).to_lowercase().contains("clear the tpm"));
}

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

//! Setup's answers. Setup keeps two files (`nonos_policy_proto::setup_record`):
//! the answers, then a marker, and writes the marker only once the answers
//! reached the store. On a boot with no store the answers still reach the
//! vfs and the marker does not. The answers are carried whenever they
//! decode, with the marker beside them: on the new disk they are kept,
//! which is what the marker says. The consent to run what the machine
//! installs travels beside them as its token, from where setup held it in
//! memory to where setup restores it from; a token that is not one stays.

use alloc::vec::Vec;

use nonos_policy_proto::setup_record::{check_record, consent_token, Answers, ANSWERS_PATH};
use nonos_policy_proto::setup_record::{CONSENT_PATH, CONSENT_STAGED_PATH, DONE, DONE_PATH};
use nonos_policy_proto::wallpapers_kept::ALL;

use super::source::CarrySource;
use crate::store::StoreBuilder;

/// Add the answers and the marker to `store`, and say what they were and
/// which wallpapers they keep: every one when there are no answers to say.
pub(super) fn carry_answers(
    src: &mut dyn CarrySource,
    store: &mut StoreBuilder,
) -> (Option<Answers>, u64) {
    let Some((answers, set)) = carry(src, store) else { return (None, ALL) };
    carry_consent(src, store);
    (Some(answers), set)
}

/// The token setup held for the installer, kept where setup restores it.
/// Without answers it is not carried: setup would run again and ask.
fn carry_consent(src: &mut dyn CarrySource, store: &mut StoreBuilder) -> Option<()> {
    let staged = core::str::from_utf8(CONSENT_STAGED_PATH).ok()?;
    let kept = core::str::from_utf8(CONSENT_PATH).ok()?;
    let token = consent_token(&src.read(staged)?)?;
    store.add_all(&[(kept, &token)]).ok()
}

fn carry(src: &mut dyn CarrySource, store: &mut StoreBuilder) -> Option<(Answers, u64)> {
    let answers_path = core::str::from_utf8(ANSWERS_PATH).ok()?;
    let done_path = core::str::from_utf8(DONE_PATH).ok()?;
    let raw: Vec<u8> = src.read(answers_path)?;
    let record = check_record(&raw).ok()?;
    store.add_all(&[(answers_path, &raw), (done_path, &DONE)]).ok()?;
    Some((record.answers, record.wallpapers_kept))
}

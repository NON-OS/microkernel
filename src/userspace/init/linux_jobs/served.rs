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

//! The served launches' installs (served_rule.rs), kept for the session.
//! Keyed by a listing the kernel admitted as a capsule's SERVES pairing
//! (app_launch_rule.rs), so it holds at most one entry for each row of
//! `serves::LISTINGS`.

use alloc::collections::BTreeMap;
use alloc::string::String;

use spin::Mutex;

use super::served_rule::{step, Step, Tries};
use super::setup_rule::{setup_said, Setup};

static TRIES: Mutex<BTreeMap<String, Tries>> = Mutex::new(BTreeMap::new());

/// What a served launch asked of init came to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Served {
    /// The core's run is queued.
    Queued,
    /// Its install is queued, moving or waiting after a failure: the launch
    /// is answered busy, so the window keeps asking until the core is placed
    /// and run, rather than looking for a core that is not there.
    Waiting,
    /// Setup's choice refuses software installed here, and nothing was
    /// queued: no install would get past that choice until it changes.
    NotAllowed,
}

/// See `queue::request_served_run`.
pub(super) fn request(listing: String, package: String) -> Served {
    let stage = super::status::get(&listing);
    let mut tries = TRIES.lock();
    match setup_said(stage, crate::security::dev_roots::local_root_enrolled()) {
        Setup::Refuses => return Served::NotAllowed,
        Setup::Changed => {
            tries.remove(&listing);
        }
        Setup::Silent => {}
    }
    let kept = tries.get(&listing).copied();
    let (next, keep) = step(stage, kept, crate::time::timestamp_millis());
    let done = match next {
        Step::Run => super::queue::request_run(package),
        Step::Wait => true,
        Step::Install => super::queue::request_install(listing.clone(), String::new()),
    };
    // An install the queue refused was not queued, so nothing is kept of it.
    if done {
        match keep {
            Some(t) => tries.insert(listing, t),
            None => tries.remove(&listing),
        };
    }
    match done && next == Step::Run {
        true => Served::Queued,
        false => Served::Waiting,
    }
}

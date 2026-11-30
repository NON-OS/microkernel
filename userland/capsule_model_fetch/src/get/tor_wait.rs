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

/*
 * Waiting for Tor before a download, rather than failing.
 * Installs download over Tor (nonos_route_link `install_route`), and on
 * a cold boot net.anon takes minutes to build its first circuit: until then
 * it refuses a stream as not connected yet. So the fetcher asks net.anon how
 * far it has got (the status ask, one byte 6, answered [3, 1, ready, step,
 * steps], or from format 2 [3, 2, ready, step, steps, available, why];
 * capsule_net_anon server/socks/progress.rs), says it ("Tor is building its
 * circuit, step 3 of 5"), and goes on once it is ready, or gives up after
 * `HOLD_MS` with Retry and a direct download offered. When net.anon says Tor
 * is unavailable it gives up at once, with the reason, rather than waiting
 * out a bound that cannot help. A
 * net.anon too old to answer the ask is taken as ready, and the stream's
 * own refusal says the rest. Pure, so model_fetch_proofs holds it.
 */

use alloc::format;
use alloc::string::String;

/* The status ask, and the longest a download waits for Tor. */
pub const STATUS_ASK: u8 = 6;
pub const HOLD_MS: i64 = 180_000;
/* Between two asks. */
pub const GAP_MS: i64 = 1_000;

/* How far Tor has got, as net.anon says it. */
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Heard {
    pub ready: bool,
    pub step: u8,
    pub steps: u8,
    /* The reason Tor is unavailable, when net.anon says it is. */
    pub unavailable: Option<u8>,
}

/* The answer in `raw`, or None for bytes that are not one. */
pub fn read(raw: &[u8]) -> Option<Heard> {
    let (ready, step, steps, unavailable) = match *raw {
        [3, 1, ready, step, steps] => (ready, step, steps, None),
        [3, 2, ready, step, steps, available, why] => match (available, why) {
            (0 | 1, 0) => (ready, step, steps, None),
            (2, 1..=u8::MAX) => (ready, step, steps, Some(why)),
            _ => return None,
        },
        _ => return None,
    };
    let sane = ready <= 1 && (1..=8).contains(&steps) && (1..=steps).contains(&step);
    sane.then_some(Heard { ready: ready == 1, step, steps, unavailable })
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Wait {
    /* Download now. */
    Go,
    /* Ask again after GAP_MS; how far it has got, if it said. */
    Again(Option<Heard>),
    /* HOLD_MS passed with Tor not up. */
    GiveUp,
    /* net.anon says Tor is unavailable, and why. */
    Unavailable(u8),
}

/*
 * What to do, with net.anon registered or not, what it answered the ask
 * (None for no answer, or one that is not a status), and how long since
 * the wait began.
 */
pub fn decide(registered: bool, heard: Option<Heard>, answered: bool, waited_ms: i64) -> Wait {
    match heard {
        Some(Heard { unavailable: Some(why), .. }) if registered => return Wait::Unavailable(why),
        Some(h) if registered && h.ready => return Wait::Go,
        /* An answer that is not a status: a net.anon older than the ask. */
        None if registered && answered => return Wait::Go,
        _ => {}
    }
    if waited_ms >= HOLD_MS {
        return Wait::GiveUp;
    }
    Wait::Again(heard.filter(|_| registered))
}

/* "Tor is building its circuit, step 3 of 5", or that it is starting. */
pub fn line(heard: Option<Heard>) -> String {
    match heard {
        Some(h) => format!("Tor is building its circuit, step {} of {}", h.step, h.steps),
        None => String::from("Tor is starting"),
    }
}

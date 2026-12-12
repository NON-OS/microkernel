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

//! The store wait before the checks. Init starts this capsule before the
//! file service, so the parent asks for its own image until it is there:
//! every copy of itself it starts is read from the store. A wait that ends
//! without the image says which of the two is missing, the file service or
//! the image, one fixed line each, and `enter` then runs what that end
//! allows. Pure over what it asks and runs, so a host proof runs both
//! (userland/std_pal_proofs).

/// The directory the store keeps its programs in.
pub(crate) const PROGRAMS: &str = "/capsules";

/// How the wait ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Store {
    /// The image of this program is there.
    Ready,
    /// The store answers and holds no image of this program.
    NoImage,
    /// Nothing answered before the wait ended.
    NoService,
}

impl Store {
    /// Why the checks do not run; None when they do.
    pub(crate) fn refusal(self) -> Option<&'static str> {
        match self {
            Store::Ready => None,
            Store::NoImage => Some(
                "the store answers and holds no image of this program: \
                 the image was sealed without the files of spawn_proof",
            ),
            Store::NoService => Some("the file service never answered"),
        }
    }

    /// Whether a suite the store carries can be started: all a suite needs
    /// of the store is its own files.
    pub(crate) fn serves(self) -> bool {
        self != Store::NoService
    }
}

/// Asks whether `image` is `there` until it is or the wait has `expired`,
/// with a `pause` between two asks; then whether the store answers at all.
pub(crate) fn wait(
    image: &str,
    mut there: impl FnMut(&str) -> bool,
    mut expired: impl FnMut() -> bool,
    mut pause: impl FnMut(),
) -> Store {
    loop {
        if there(image) {
            return Store::Ready;
        }
        if expired() {
            break;
        }
        pause();
    }
    if there(PROGRAMS) {
        Store::NoImage
    } else {
        Store::NoService
    }
}

/// The first line of the parent, said before the store wait: a run that
/// shows it and nothing after it waited or stopped in the wait; one that
/// does not show it never reached main, or its stdout never reached the
/// console.
pub(crate) const START: &str = "NONOS spawn proof START";

/// The line that ends the checks of this capsule, which a run waits for.
pub(crate) const DONE: &str = "NONOS SPAWN PROOF DONE";

/// Says START, then runs the store `wait` and what its end allows, in
/// order: `prepare` wherever the store answers, so the suites start from the
/// same state after the checks or without them; the `checks`, or the line
/// that says why none runs; the DONE line; then the `suites`, which need
/// only their own files.
pub(crate) fn enter(
    mut say: impl FnMut(&str),
    wait: impl FnOnce() -> Store,
    prepare: impl FnOnce(),
    checks: impl FnOnce(),
    suites: impl FnOnce(),
) {
    say(START);
    let end = wait();
    if end.serves() {
        prepare();
    }
    match end.refusal() {
        Some(why) => say(&format!("NONOS spawn proof FAIL store: {why}")),
        None => checks(),
    }
    say(DONE);
    if end.serves() {
        suites();
    }
}

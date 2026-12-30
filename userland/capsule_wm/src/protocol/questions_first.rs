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
//! The focus questions waiting in the queue, answered before the window
//! manager tells anyone of a change. The input router asks which window
//! has the focus at each key press and waits a short time for the answer;
//! after a raise or a close the state is already new when the request has
//! been served, so every question already in the queue is answered from it
//! before the owners are told and the subscribers hear of it. The first
//! message that is not a question is held, to be served next in its turn,
//! so the order of everything else holds. Pure: wm_proofs holds it.

/// The most questions answered between two served requests.
pub const QUESTIONS_MAX: usize = 32;

/// What `next` (the queue read without waiting) gave.
pub enum Took<M> {
    /// Nothing waits.
    Empty,
    /// A message, and whether it is a focus question.
    Message(M, bool),
}

/// Answer the questions `next` reads into `buf`, through `answer`, up to
/// QUESTIONS_MAX, and hold the first other message in `held` (its bytes
/// stay in `buf`). How many were answered. With a message already held
/// nothing is read: it is served first.
pub fn questions_first<M, B: ?Sized>(
    held: &mut Option<M>,
    buf: &mut B,
    mut next: impl FnMut(&mut B) -> Took<M>,
    mut answer: impl FnMut(&B, &M),
) -> usize {
    if held.is_some() {
        return 0;
    }
    let mut answered = 0;
    while answered < QUESTIONS_MAX {
        match next(buf) {
            Took::Empty => break,
            Took::Message(m, true) => {
                answer(buf, &m);
                answered += 1;
            }
            Took::Message(m, false) => {
                *held = Some(m);
                break;
            }
        }
    }
    answered
}

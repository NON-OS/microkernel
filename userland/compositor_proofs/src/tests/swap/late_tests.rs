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

//! A present that had no answer in time, against the compositor, in every
//! order the compositor and the client may take their steps: the late take
//! of that present or its loss, the release of each buffer the compositor
//! let go, the client reading the release counts, and the client painting
//! and presenting again. Whatever the order, the client never draws in a
//! buffer the compositor shows, may yet show, or has yet to release; and
//! once the compositor took the present and released what it replaced, both
//! agree on the buffer shown and none stays held. A window whose present
//! the compositor dropped asks for a new binding (app_skeleton
//! runner/unstick.rs): from any order, a compositor that answers from then
//! on has the window painting again.

use crate::swapchain::swapchain::{Chain, Slot};
use crate::swapchain::swapchain_damage::Damage;

const ALL: Damage = Damage { x: 0, y: 0, width: 8, height: 8 };

#[derive(Clone, Copy, Debug)]
enum Step {
    /// The compositor takes the present that had no answer.
    Take,
    /// The compositor drops it, never to take it.
    Lose,
    /// The compositor releases the oldest buffer it let go.
    Release,
    /// The client reads every release count.
    Poll,
    /// The client takes a free buffer, draws and presents it, taken at once.
    /// While the present with no answer is still in the compositor's inbox,
    /// the compositor reaches that one first, taking it (`true`) or dropping
    /// it, after the client read the counts it presents against.
    Paint(bool),
    /// The client, a buffer held with no release for long, takes a new
    /// binding: fresh buffers, the first shown, the old ones given up whole.
    Rebind,
}

const STEPS: [Step; 7] = [
    Step::Take,
    Step::Lose,
    Step::Release,
    Step::Poll,
    Step::Paint(true),
    Step::Paint(false),
    Step::Rebind,
];

struct World {
    client: Chain,
    count: usize,
    /// What the compositor shows, the buffers it let go and has yet to
    /// release, each buffer's release count, and the present with no
    /// answer while it may still be taken.
    shows: usize,
    letting_go: Vec<usize>,
    fences: [u32; 3],
    pending: Option<usize>,
    /// The compositor dropped that present.
    lost: bool,
}

impl World {
    /// Buffer 0 shown, buffer 1 drawn and presented with no answer.
    fn new(count: usize) -> World {
        let mut client = Chain::new(count).expect("chain");
        client.adopt(0).expect("first");
        let (i, _) = client.acquire().expect("free");
        assert_eq!(i, 1);
        let fences = [0u32; 3];
        client.ran_out(i, |j| fences[j]).expect("drawing");
        World { client, count, shows: 0, letting_go: vec![], fences, pending: Some(i), lost: false }
    }

    fn holds(&self, b: usize) -> bool {
        self.shows == b || self.letting_go.contains(&b) || self.pending == Some(b)
    }

    fn take(&mut self, b: usize) {
        self.letting_go.push(self.shows);
        self.shows = b;
    }

    /// Whether the step could be taken.
    fn step(&mut self, s: Step) -> bool {
        match s {
            Step::Take | Step::Lose => {
                let Some(b) = self.pending.take() else { return false };
                if matches!(s, Step::Take) {
                    self.take(b);
                } else {
                    self.lost = true;
                }
            }
            Step::Release => {
                if self.letting_go.is_empty() {
                    return false;
                }
                let b = self.letting_go.remove(0);
                self.fences[b] += 1;
            }
            Step::Poll => (0..self.count).for_each(|b| self.client.fence(b, self.fences[b])),
            Step::Paint(late_taken) => {
                if self.pending.is_none() && !late_taken {
                    return false;
                }
                let Some((k, _)) = self.client.acquire() else { return false };
                let fences = self.fences;
                if let Some(b) = self.pending.take() {
                    if late_taken {
                        self.take(b);
                    } else {
                        self.lost = true;
                    }
                }
                self.take(k);
                self.client.present(k, ALL, |j| fences[j]).expect("drawing");
            }
            Step::Rebind => {
                if !self.client.held() {
                    return false;
                }
                self.client = Chain::new(self.count).expect("chain");
                self.client.adopt(0).expect("first");
                (self.shows, self.fences, self.pending, self.lost) = (0, [0; 3], None, false);
                self.letting_go.clear();
            }
        }
        true
    }

    fn safe(&self, path: &[Step]) {
        for b in 0..self.count {
            let mine = matches!(self.client.slot(b), Some(Slot::Free | Slot::Drawing));
            assert!(
                !(mine && self.holds(b)),
                "buffer {b} drawn while the compositor holds it: {path:?}"
            );
        }
    }
}

fn walk(count: usize, path: &mut Vec<Step>, depth: usize) -> usize {
    let mut seen = 0;
    for s in STEPS {
        let mut w = World::new(count);
        let mut ok = true;
        for &p in path.iter() {
            ok &= w.step(p);
        }
        if !ok || !w.step(s) {
            continue;
        }
        path.push(s);
        w.safe(path);
        settled(count, path);
        assert!(paints_again(count, path), "the window never paints again: {path:?}");
        seen += 1;
        if depth > 0 {
            seen += walk(count, path, depth - 1);
        }
        path.pop();
    }
    seen
}

/// The world after `path`, the compositor answering from then on: it takes
/// or drops what is pending, releases all it let go, the client reads the
/// counts and paints; a client with none to paint in, a buffer still held,
/// takes a new binding and paints in that.
fn paints_again(count: usize, path: &[Step]) -> bool {
    let mut w = World::new(count);
    for &p in path {
        w.step(p);
    }
    for _ in 0..2 {
        w.step(Step::Take);
        while w.step(Step::Release) {}
        w.step(Step::Poll);
        if w.step(Step::Paint(true)) {
            return true;
        }
        if !w.step(Step::Rebind) {
            return false;
        }
    }
    false
}

/// The world after `path`, once nothing is pending and every let-go buffer
/// is released and read: the two sides agree on what is shown, and a buffer
/// stays held only if its present was lost.
fn settled(count: usize, path: &[Step]) {
    let mut w = World::new(count);
    for &p in path {
        w.step(p);
    }
    if w.pending.is_some() {
        return;
    }
    while w.step(Step::Release) {}
    w.step(Step::Poll);
    w.safe(path);
    let held = (0..count).filter(|&b| matches!(w.client.slot(b), Some(Slot::Held { .. }))).count();
    if !w.lost {
        assert_eq!(w.client.shown(), Some(w.shows), "both sides show one buffer: {path:?}");
        assert_eq!(held, 0, "a taken present leaves nothing held: {path:?}");
    }
}

#[test]
fn a_present_with_no_answer_never_has_its_buffer_drawn_while_the_compositor_holds_it() {
    for count in [2, 3] {
        let seen = walk(count, &mut Vec::new(), 12);
        assert!(seen > 2_000, "{seen} orders walked with {count} buffers");
    }
}

#[test]
fn a_late_take_hands_the_held_buffer_the_screen_and_frees_the_one_it_replaced() {
    let mut w = World::new(2);
    assert_eq!(w.client.acquire(), None, "the held one is not free, nor the shown one");
    assert!(w.step(Step::Take) && w.step(Step::Release) && w.step(Step::Poll));
    assert_eq!(w.client.shown(), Some(1), "the late present is shown");
    assert_eq!(w.client.slot(0), Some(Slot::Free), "the one it replaced was let go");
    assert!(w.step(Step::Paint(true)), "and is drawn in again");
}

#[test]
fn a_window_whose_present_was_dropped_paints_in_a_new_binding() {
    let mut w = World::new(2);
    assert!(w.step(Step::Lose) && !w.step(Step::Release) && w.step(Step::Poll));
    assert!(!w.step(Step::Paint(true)), "two buffers, one shown, one held: none to paint in");
    assert!(w.step(Step::Rebind), "held with no release: a new binding");
    assert!(!w.client.held());
    assert!(w.step(Step::Paint(true)), "and the window paints");
    assert!(!w.step(Step::Rebind), "nothing held: no binding asked");
}

#[test]
fn a_lost_present_keeps_its_buffer_held_and_the_shown_one_shown() {
    let mut w = World::new(3);
    assert!(w.step(Step::Lose) && w.step(Step::Poll));
    assert_eq!(w.client.shown(), Some(0));
    assert!(matches!(w.client.slot(1), Some(Slot::Held { .. })), "never drawn in");
    assert!(w.step(Step::Paint(true)) && w.step(Step::Release) && w.step(Step::Poll));
    assert_eq!(w.client.slot(0), Some(Slot::Free), "the shown one retired at its count then");
}

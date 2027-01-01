// NONOS Operating System (AGPL-3.0-or-later)
//! What both sides of a proof share: whether the adapter is in its port and
//! its cable in the router, when it is torn out, and what was seen.

use std::sync::{Arc, Mutex, MutexGuard};

use crate::router::Router;

#[derive(Default)]
pub struct State {
    pub plugged: bool,
    /// Counts the times an adapter was put in, so each is a fresh one.
    pub plugs: u32,
    /// The connect-change bit, until the port is next addressed.
    pub changed: bool,
    pub carrier: bool,
    /// The adapter is torn out in the middle of this many bulk OUTs from now.
    pub torn_at: Option<u32>,
    /// Control requests from now on that the adapter does not answer.
    pub deaf: u32,
    /// The interrupt endpoint fails, and GET_STATUS is a STALL.
    pub dumb: bool,
    pub router: Router,
    pub seen: Seen,
}

/// What the controller was asked, for the proofs to read.
#[derive(Default)]
pub struct Seen {
    pub enabled: Vec<u8>,
    pub disabled: Vec<u8>,
    /// Transfers asked of an adapter that is gone.
    pub on_gone: u32,
    pub addressed: u32,
}

#[derive(Clone, Default)]
pub struct Cable(Arc<Mutex<State>>);

impl Cable {
    pub fn look(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn plug(&self) {
        let mut s = self.look();
        (s.plugged, s.changed, s.torn_at) = (true, true, None);
        s.plugs += 1;
    }

    pub fn unplug(&self) {
        let mut s = self.look();
        s.plugged = false;
        s.router.waiting.clear();
    }

    pub fn carrier(&self, up: bool) {
        let mut s = self.look();
        s.carrier = up;
        s.router.waiting.clear();
    }
}

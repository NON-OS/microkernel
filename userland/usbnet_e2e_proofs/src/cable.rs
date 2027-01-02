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
    /// The connect-change bit: a read of the ports takes it, whoever reads.
    pub changed: bool,
    pub carrier: bool,
    /// The adapter is torn out in the middle of this many bulk OUTs from now.
    pub torn_at: Option<u32>,
    /// The same for this many frames in from now.
    pub torn_in: Option<u32>,
    /// The adapter is gone by this many requests from now, whatever they are.
    pub torn_on: Option<u32>,
    /// The state of the port: 0 while no driver has its device addressed.
    pub held: u8,
    /// driver.xhci0 has not registered yet.
    pub no_host: bool,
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

impl State {
    pub fn tear(&mut self) {
        (self.plugged, self.torn_at, self.torn_in, self.torn_on) = (false, None, None, None);
        self.router.waiting.clear();
    }

    /// One more of what `left` counts; whether it was the last.
    pub fn last(left: &mut Option<u32>) -> bool {
        *left = left.map(|n| n - 1);
        *left == Some(0)
    }
}

#[derive(Clone, Default)]
pub struct Cable(Arc<Mutex<State>>);

impl Cable {
    pub fn look(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn plug(&self) {
        let mut s = self.look();
        (s.plugged, s.changed) = (true, true);
        s.plugs += 1;
    }

    pub fn unplug(&self) {
        self.look().tear();
    }

    /// In its port since before the machine started: no change to report.
    pub fn since_boot(&self) {
        self.plug();
        self.look().changed = false;
    }

    pub fn carrier(&self, up: bool) {
        let mut s = self.look();
        s.carrier = up;
        s.router.waiting.clear();
    }
}

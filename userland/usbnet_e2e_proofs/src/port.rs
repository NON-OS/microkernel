// NONOS Operating System (AGPL-3.0-or-later)
//! A root port of the controller, and the adapter in it.

use std::sync::MutexGuard;

use crate::cable::{Cable, State};
use crate::kinds::{Adapter, Kind};

/// The adapter is made anew for every plug.
pub struct Port {
    kind: &'static Kind,
    pub cable: Cable,
    adapter: Box<dyn Adapter>,
    made_for: u32,
}

impl Port {
    pub fn new((kind, cable): (&'static Kind, Cable)) -> Self {
        Self { kind, cable, adapter: (kind.plug)(), made_for: 0 }
    }

    /// The adapter and the cable as they are now.
    pub fn look(&mut self) -> (&mut Box<dyn Adapter>, MutexGuard<'_, State>) {
        let s = self.cable.look();
        if s.plugs != self.made_for {
            (self.made_for, self.adapter) = (s.plugs, (self.kind.plug)());
        }
        self.adapter.carrier(s.carrier);
        (&mut self.adapter, s)
    }
}

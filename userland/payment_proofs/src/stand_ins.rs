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

//! Stand-ins for the capsule_payment modules handlers/orders.rs names that ask
//! the kernel: `meter::now_ms` (the clock), `keys::random` (the random
//! source), `orders::{offers, find}` (the sealed offer and order files) and
//! `jobs::Work` (the job table). Each answers from the `Rig` of this thread, which
//! a test sets before it calls a handler, and notes what it was asked.

use std::cell::RefCell;

use nonos_nox_meter::escrow::KeptOffer;
use nonos_nox_meter::orders::Order;

/// What the stand-ins answer, and what they were asked.
#[derive(Default)]
pub struct Rig {
    /// The clock, in milliseconds.
    pub now_ms: u64,
    /// The byte every draw fills the buffer with; None answers EAGAIN, as the
    /// device answers a short or all-zero draw.
    pub fill: Option<u8>,
    /// The live kept offers.
    pub offers: Vec<(usize, KeptOffer)>,
    /// The kept orders.
    pub orders: Vec<Order>,
    /// How many draws were asked for.
    pub draws: usize,
    /// The time, in seconds, each read of the kept offers was asked at.
    pub offers_at: Vec<u64>,
}

thread_local! {
    static RIG: RefCell<Rig> = RefCell::new(Rig::default());
}

/// `rig` is what the stand-ins on this thread answer from now on.
pub fn set(rig: Rig) {
    RIG.with(|r| *r.borrow_mut() = rig);
}

/// `f` over the rig of this thread.
pub fn with<T>(f: impl FnOnce(&mut Rig) -> T) -> T {
    RIG.with(|r| f(&mut r.borrow_mut()))
}

pub mod jobs {
    use nonos_nox_meter::flow::Work as Job;

    /// The job table: every job a handler started, with the pid it is for.
    #[derive(Default)]
    pub struct Work {
        pub started: Vec<(u32, Job)>,
    }
}

pub mod meter {
    /// The meter state the handlers pass along untouched.
    pub struct Meter;

    pub fn now_ms() -> u64 {
        super::with(|r| r.now_ms)
    }
}

pub mod keys {
    use nonos_payment_proto::EAGAIN;

    pub fn random(out: &mut [u8]) -> Result<(), i32> {
        super::with(|r| {
            r.draws += 1;
            out.fill(r.fill.ok_or(EAGAIN)?);
            Ok(())
        })
    }
}

pub mod orders {
    use nonos_nox_meter::escrow::KeptOffer;
    use nonos_nox_meter::orders::Order;
    use nonos_payment_proto::ENOENT;

    /// Every live offer, with its slot.
    pub fn offers(now: u64) -> Result<Vec<(usize, KeptOffer)>, i32> {
        super::with(|r| {
            r.offers_at.push(now);
            Ok(r.offers.clone())
        })
    }

    pub fn find(order_id: &[u8; 32]) -> Result<Order, i32> {
        super::with(|r| r.orders.iter().find(|o| o.order_id == *order_id).copied().ok_or(ENOENT))
    }
}

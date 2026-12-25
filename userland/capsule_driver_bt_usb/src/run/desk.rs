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

//! the desk of driver.bt_usb0: the board, and the inbox NBTC requests land in.
//! The only way of the capsule to sleep is a receive on that inbox with a
//! timeout, so every wait answers what arrives meanwhile, at once: the
//! kernel pairs a reply with the request its server took last, and the
//! caller waits in its call until then.

use alloc::rc::Rc;
use core::cell::{RefCell, RefMut};

use super::kept::Kept;
use super::power::Power;
use super::serve::{now, serve};
use crate::nbtc::Board;
use nonos_libc::bringup::{recv_turn, RecvTurn};
use nonos_libc::{ipc_recv_from, mk_idle_ms};
use nonos_policy_proto::Field;

const INBOX: u64 = 0;
/// Room for any NBTC request: the header and five octets at most; a longer
/// message is cut here and refused as malformed.
const RX_MAX: usize = 64;

/// Shared by the link environment and the USB pipes, whose waits answer
/// requests in the middle of an HCI exchange.
#[derive(Clone)]
pub struct Desk(Rc<RefCell<Board<Kept>>>, Rc<RefCell<Power>>);

/// The longest a look at the Bluetooth setting waits for the store.
const SETTING_MS: u64 = 25;

impl Desk {
    pub fn new(board: Board<Kept>) -> Self {
        Self(Rc::new(RefCell::new(board)), Rc::new(RefCell::new(Power::new())))
    }

    /// Whether the radio may be up: the Bluetooth setting, read from the
    /// policy store once a second at most (`power.rs`).
    pub fn powered(&self) -> bool {
        self.1.borrow_mut().on(now(), setting)
    }

    /// Whether the Bluetooth setting has been read yet.
    pub fn setting_known(&self) -> bool {
        self.1.borrow().known()
    }

    /// The board, for the environment of the link. No wait runs while it is
    /// held: the calls of the environment make no HCI exchange.
    pub fn board(&self) -> RefMut<'_, Board<Kept>> {
        self.0.borrow_mut()
    }

    /// About `ms` milliseconds, answering each request that arrives.
    pub fn wait(&self, ms: u64) {
        self.wait_for(ms, |_| false);
    }

    /// As `wait`, but done as soon as a request answered leaves `done` true
    /// of the board: a wait that a request ends rather than a clock.
    pub fn wait_for(&self, ms: u64, done: impl Fn(&Board<Kept>) -> bool) {
        let until = now().saturating_add(ms);
        let mut rx = [0u8; RX_MAX];
        loop {
            let left = until.saturating_sub(now()).max(1);
            let mut from = 0u32;
            let n = ipc_recv_from(INBOX, &mut rx[..], left, &mut from, None);
            match recv_turn(n) {
                RecvTurn::Serve => {}
                RecvTurn::Again => return,
                // A receive that failed without waiting: sleep out the rest
                // here, so a pause between two looks at the controller stays
                // a pause and a scan on one core leaves it to the desktop.
                RecvTurn::Park => {
                    let _ = mk_idle_ms(left);
                    return;
                }
            }
            // The messages of the kernel carry pid 0 and wait on no reply.
            if from != 0 {
                serve(&self.0, &rx[..(n as usize).min(RX_MAX)], from);
                if self.0.try_borrow().is_ok_and(|b| done(&b)) {
                    return;
                }
            }
            if now() >= until {
                return;
            }
        }
    }
}

/// The Bluetooth setting as the policy store answers it, if it does.
fn setting() -> Option<bool> {
    let policy = nonos_policy_client::lookup()?;
    nonos_policy_client::get_bool_within(policy, Field::BluetoothRadio, SETTING_MS)
}

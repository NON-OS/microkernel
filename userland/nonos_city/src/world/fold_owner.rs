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
//! The owner at the town hall, the treasury, and the Agora.

use alloc::string::ToString;

use nonos_eventlog::{
    Command, CommandOp, Message, PeerVisit, Permission, SealedApproval, TestSealed, Wallet,
    WalletOp,
};

use super::city::{keep_last, City, PEERS_KEPT};

impl City {
    pub(crate) fn wallet(&mut self, t: u64, e: &Wallet<'_>) {
        let h = &mut self.hall;
        match e.op {
            WalletOp::Earned => h.earned = h.earned.saturating_add(e.amount),
            WalletOp::Spent => h.spent = h.spent.saturating_add(e.amount),
            WalletOp::Escrowed => h.escrowed = h.escrowed.saturating_add(e.amount),
            WalletOp::Released => h.escrowed = h.escrowed.saturating_sub(e.amount),
            WalletOp::Slashed => {
                h.escrowed = h.escrowed.saturating_sub(e.amount);
                h.slashed = h.slashed.saturating_add(e.amount);
            }
        }
        h.last_ms = t;
    }

    pub(crate) fn permission(&mut self, t: u64, e: &Permission<'_>) {
        if e.granted {
            self.hall.grants += 1;
        } else {
            self.hall.withdrawals += 1;
        }
        self.hall.last_ms = t;
    }

    pub(crate) fn test_sealed(&mut self, t: u64, e: &TestSealed<'_>) {
        self.hall.pending.insert(e.digest, e.suite.to_string());
        self.hall.last_ms = t;
    }

    pub(crate) fn sealed_approval(&mut self, t: u64, e: &SealedApproval<'_>) {
        self.hall.pending.remove(&e.digest);
        if e.approved {
            self.hall.approvals += 1;
        } else {
            self.hall.rejections += 1;
        }
        self.hall.last_ms = t;
    }

    pub(crate) fn command(&mut self, t: u64, e: &Command<'_>) {
        self.hall.last_ms = t;
        match e.op {
            CommandOp::Assign => {
                let agent = self.agent(e.agent, t);
                agent.task = Some(e.task);
                agent.halted = false;
            }
            CommandOp::Halt => self.agent(e.agent, t).halted = true,
            CommandOp::Rezone => {
                self.rezoned.insert(e.task, e.arg.to_string());
            }
            CommandOp::Law => {
                let (name, value) = e.arg.split_once('=').unwrap_or((e.arg, ""));
                self.hall.laws.insert(name.to_string(), value.to_string());
            }
        }
    }

    fn met(&mut self, t: u64, peer: [u8; 32]) {
        if !self.agora.peers.contains(&peer) {
            keep_last(&mut self.agora.peers, peer, PEERS_KEPT);
        }
        self.agora.last_ms = t;
    }

    pub(crate) fn peer_visit(&mut self, t: u64, e: &PeerVisit) {
        self.agora.visits += 1;
        self.met(t, e.peer);
    }

    pub(crate) fn message(&mut self, t: u64, e: &Message<'_>) {
        if e.inbound {
            self.agora.messages_in += 1;
        } else {
            self.agora.messages_out += 1;
        }
        self.met(t, e.peer);
    }
}

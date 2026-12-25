/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors (AGPL-3.0-or-later)
 */

//! The Wi-Fi panel's view of the driver's link and of the saved networks.
//!
//! Saved networks are held here by name only: the passphrases stay sealed in
//! the store, and a list opened to read the names is wiped as it drops.

use nonos_wifi_client::{Driver, Dropped, Link, LinkEnded, SavedError, ScanNetwork, SLOTS};

use super::join_step::JoinStep;
use super::pending::Pending;

pub struct WifiExtra {
    /// The Wi-Fi driver service registered, if any.
    pub driver: Option<Driver>,
    /// Its link as it last reported it.
    pub link: Option<Link>,
    /// Whether a network joined from this panel is remembered. Off until the
    /// person turns it on: nothing is kept unless asked for.
    pub remember: bool,
    /// Whether this boot keeps state, which remembering needs.
    pub keeps: bool,
    pub saved: [ScanNetwork; SLOTS],
    pub saved_count: usize,
    /// Why the saved networks could not be read, when they could not.
    pub saved_err: Option<SavedError>,
    /// What the last remember or forget did, for the panel to say.
    pub notice: Option<&'static str>,
    /// The network the last remember dropped to make room, named after its
    /// notice on screen and nowhere else.
    pub dropped: Option<Dropped>,
    /// A scan or join asked for and not yet run (`state/wifi/pending.rs`).
    pub pending: Pending,
    /// The network a pending join is for; its passphrase waits in the
    /// panel's passphrase buffer until the join runs, then is wiped.
    pub join_net: ScanNetwork,
    /// The link was last seen ended on its own (`note_link`).
    pub lost_seen: bool,
    /// The link came back after it was seen lost, with no join from this
    /// page since: the network was joined again on its own.
    pub rejoined: bool,
    /// The network the link was last seen up on: a lost link names none.
    last_up: [u8; SSID_ROOM],
    last_up_len: usize,
    /// When the driver was handed the join that is out, if one is.
    pub join_out_ms: Option<i64>,
    /// When the driver last said a join from this page succeeded; cleared
    /// once the page no longer shows it joined.
    pub joined_ms: Option<i64>,
    /// The join step last said on serial, so each is said once
    /// (`step_said.rs`).
    pub said_step: Option<JoinStep>,
}

/// The longest network name.
const SSID_ROOM: usize = 32;

impl WifiExtra {
    pub const fn new() -> Self {
        Self {
            driver: None,
            link: None,
            remember: false,
            keeps: false,
            saved: [ScanNetwork::EMPTY; SLOTS],
            saved_count: 0,
            saved_err: None,
            notice: None,
            dropped: None,
            pending: Pending::Idle,
            join_net: ScanNetwork::EMPTY,
            lost_seen: false,
            rejoined: false,
            last_up: [0; SSID_ROOM],
            last_up_len: 0,
            join_out_ms: None,
            joined_ms: None,
            said_step: None,
        }
    }

    /// Read the link just refreshed: one up names its network, one that
    /// ended on its own marks the loss, one up again after a loss was joined
    /// again on its own, and one the person left forgets both.
    pub fn note_link(&mut self) {
        let Some(l) = self.link else { return };
        if l.associated {
            let ssid = l.ssid();
            let n = ssid.len().min(SSID_ROOM);
            self.last_up[..n].copy_from_slice(&ssid[..n]);
            self.last_up_len = n;
            self.rejoined |= core::mem::take(&mut self.lost_seen);
            return;
        }
        match l.ended {
            LinkEnded::Lost => (self.lost_seen, self.rejoined) = (true, false),
            LinkEnded::Left => (self.lost_seen, self.rejoined) = (false, false),
            LinkEnded::No => {}
        }
    }

    /// A join from this page: what it did is said on its own row, so the
    /// link no longer reads as joined again on its own.
    pub fn forget_rejoin(&mut self) {
        (self.lost_seen, self.rejoined) = (false, false);
    }

    /// The network the link was last seen up on.
    pub fn last_up(&self) -> &[u8] {
        &self.last_up[..self.last_up_len]
    }

    /// The lost network will be joined again on its own once it is back:
    /// net_core rejoins only a saved network, on a boot that keeps state.
    pub fn rejoins(&self) -> bool {
        self.lost_seen && self.keeps && self.is_saved(self.last_up())
    }

    /// The name of the network the radio is associated with, if it is.
    pub fn joined(&self) -> Option<&[u8]> {
        self.link.as_ref().filter(|l| l.associated).map(|l| l.ssid())
    }

    pub fn is_saved(&self, ssid: &[u8]) -> bool {
        self.saved[..self.saved_count].iter().any(|n| n.ssid() == ssid)
    }
}

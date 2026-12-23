//! What the network step holds between keys.

use nonos_wifi_client::{wipe, Driver, DriverStage, Dropped, SavedError, ScanNetwork, PASS_MAX};

/// The most scanned networks listed under "No network".
pub const NETS_MAX: usize = 6;

pub struct NetState {
    pub driver: Option<Driver>,
    pub stage: Option<DriverStage>,
    /// Why bring-up stopped, when the driver reports it (`StopWhy`).
    pub stop: Option<nonos_wifi_client::StopWhy>,
    pub nets: [ScanNetwork; NETS_MAX],
    pub count: usize,
    /// Row: 0 is "No network", 1 and on are `nets`.
    pub sel: u8,
    /// The passphrase editor is open for the selected network.
    pub typing: bool,
    pub pass: [u8; PASS_MAX],
    pub pass_len: usize,
    /// The passphrase is drawn as typed rather than as stars (Tab).
    pub show: bool,
    /// The network joined in this step, held until review commits.
    pub joined: Option<ScanNetwork>,
    /// A join is running; the screen says so while the call blocks.
    pub joining: bool,
    /// The status code of the last join, for the line that says what happened,
    /// and the network it was of: the list may be on another by then.
    pub result: Option<i32>,
    pub tried: ScanNetwork,
    /// Remember the joined network. Offered only when the mode keeps state.
    pub remember: bool,
    /// Why remembering cannot be turned on, when it was tried and cannot.
    pub cannot_keep: Option<SavedError>,
    /// The network joined is remembered, or why review could not do it.
    pub kept: bool,
    pub unkept: Option<SavedError>,
    /// The saved network remembering this one dropped, for review to name.
    pub dropped: Option<Dropped>,
    /// When the list was last refreshed, in milliseconds since boot.
    pub polled_ms: i64,
}

impl Default for NetState {
    fn default() -> Self {
        Self::new()
    }
}

impl NetState {
    pub const fn new() -> Self {
        Self {
            driver: None,
            stage: None,
            stop: None,
            nets: [ScanNetwork::EMPTY; NETS_MAX],
            count: 0,
            sel: 0,
            typing: false,
            pass: [0; PASS_MAX],
            pass_len: 0,
            show: false,
            joined: None,
            joining: false,
            result: None,
            tried: ScanNetwork::EMPTY,
            remember: false,
            cannot_keep: None,
            kept: false,
            unkept: None,
            dropped: None,
            polled_ms: 0,
        }
    }

    /// The network on the selected row, if the row is one.
    pub fn selected(&self) -> Option<ScanNetwork> {
        let i = (self.sel as usize).checked_sub(1)?;
        (i < self.count).then(|| self.nets[i])
    }

    /// The network joined is remembered, or will be when review commits:
    /// only one whose passphrase is still held can be saved.
    pub fn remembers(&self) -> bool {
        self.kept || (self.remember && self.pass_len > 0)
    }

    /// Forget what was typed, from memory as well as from the screen.
    pub fn wipe_pass(&mut self) {
        wipe(&mut self.pass);
        self.pass_len = 0;
        self.typing = false;
        self.show = false;
    }
}

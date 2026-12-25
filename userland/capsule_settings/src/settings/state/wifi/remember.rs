/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors (AGPL-3.0-or-later)
 */

//! Whether the panel remembers the networks it joins. Remembering one is the
//! join's last step, on the worker that holds its passphrase
//! (`state/wifi/worker.rs`).

use nonos_wifi_client::sealing_ready;

use super::super::model::State;

/// Turn remembering on or off. It stays off on a boot that keeps nothing,
/// and turning it on first checks there is a store and a TPM key, so the
/// panel says now, not after a join, why it cannot.
pub fn toggle_remember(state: &mut State) {
    if state.wifi.remember || !state.wifi.keeps {
        state.wifi.remember = false;
        return;
    }
    match sealing_ready() {
        Ok(()) => state.wifi.remember = true,
        Err(e) => state.wifi.notice = Some(e.text()),
    }
}

/// Whether a join's password is kept: only when the join took (the driver's
/// status 0, the password checked by the handshake) and remembering is on.
/// A wrong password, a network not found or any other failed join keeps
/// nothing; a join that took and then got no address, or reaches no
/// internet, had the right password.
pub fn keeps_password(code: i32, remember: bool) -> bool {
    code == 0 && remember
}

/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors (AGPL-3.0-or-later)
 */

//! The order of the scanned networks: the saved ones first, since they
//! join with what was kept, then the strongest signal first, so the most
//! reachable head the list. Names break a tie, so the same scan always
//! reads the same. The cursor stays on the network it was on.

use core::cmp::Reverse;

use nonos_wifi_client::ScanNetwork;

use crate::settings::state::State;

/// Put the scanned networks in order, keeping the cursor on its network.
pub fn order(state: &mut State) {
    let n = state.wifi_network_count.min(state.wifi_networks.len());
    let on = state.wifi_networks.get(state.wifi_cursor).filter(|_| state.wifi_cursor < n).copied();
    let wifi = &state.wifi;
    let key = |net: &ScanNetwork| (Reverse(wifi.is_saved(net.ssid())), Reverse(net.signal));
    state.wifi_networks[..n]
        .sort_unstable_by(|a, b| key(a).cmp(&key(b)).then(a.ssid().cmp(b.ssid())));
    if let Some(net) = on {
        let at = state.wifi_networks[..n].iter().position(|m| m.ssid() == net.ssid());
        state.wifi_cursor = at.unwrap_or(state.wifi_cursor);
    }
}

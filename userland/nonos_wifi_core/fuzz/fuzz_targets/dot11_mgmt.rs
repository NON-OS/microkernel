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

//! Any bytes as the frames a station reads before it has joined: a beacon or
//! probe response with its RSN, RSNX and rate elements, the join choice made
//! from them, an association or authentication answer, and an EAPOL-Key frame
//! with its key data walked as the supplicant walks it once unwrapped. None
//! panics, and every slice a reader hands out lies inside its input. The first
//! byte picks the frame type written over the frame control and whether the
//! EAPOL key data length is set to the rest of the input, so mutations reach
//! the readers behind those gates as well as the gates themselves.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_wifi_core::dot11::header::*;
use nonos_wifi_core::dot11::ies::{
    ap_rates, beacon_tags, find_element, EID_RSN, EID_RSNX, SUPPORTED_RATES_MAX,
};
use nonos_wifi_core::dot11::parse::*;
use nonos_wifi_core::eapol::kde::{parse_key_data, KeyData};
use nonos_wifi_core::eapol::parse::{parse as parse_eapol, HEADER_LEN};
use nonos_wifi_core::rsn::{parse_rsne, rsnxe::advertises_h2e, select, Ciphers, JoinPolicy};

const SUBTYPES: [u8; 5] =
    [SUBTYPE_BEACON, SUBTYPE_PROBE_RESP, SUBTYPE_ASSOC_RESP, SUBTYPE_REASSOC_RESP, SUBTYPE_AUTH];

fn inside(outer: &[u8], inner: &[u8]) -> bool {
    let (lo, hi) = (outer.as_ptr() as usize, outer.as_ptr() as usize + outer.len());
    let at = inner.as_ptr() as usize;
    inner.is_empty() || (at >= lo && at + inner.len() <= hi)
}

fn shape(data: &[u8]) -> Vec<u8> {
    let Some((&mode, rest)) = data.split_first() else { return Vec::new() };
    let mut raw = rest.to_vec();
    let pick = usize::from(mode & 7);
    if pick < SUBTYPES.len() && raw.len() >= 2 {
        raw[..2].copy_from_slice(&frame_control(TYPE_MGMT, SUBTYPES[pick]).to_le_bytes());
    }
    if mode & 8 != 0 && raw.len() >= HEADER_LEN {
        let n = u16::try_from(raw.len() - HEADER_LEN).unwrap_or(u16::MAX);
        raw[97..99].copy_from_slice(&n.to_be_bytes());
    }
    raw
}

fn join(tags: &[u8]) {
    // The rates fall back to the 802.11b/g set, so they are not of the tags.
    let rates = ap_rates(tags);
    assert!(rates.len <= rates.rates.len() && rates.supported().len() <= SUPPORTED_RATES_MAX);
    assert_eq!(rates.supported().len() + rates.extended().len(), rates.len);
    // Elements come whole; the readers take what follows id and length, as
    // mlme/judge.rs hands it to them.
    let rsnx = find_element(tags, EID_RSNX);
    let h2e = rsnx.is_some_and(|e| advertises_h2e(&e[2..])) || rates.requires_h2e;
    let Some(elem) = find_element(tags, EID_RSN) else { return };
    assert!(inside(tags, elem) && elem.len() == 2 + usize::from(elem[1]));
    let Some(ap) = parse_rsne(&elem[2..]) else { return };
    let gcmp = JoinPolicy::ANY.with_ciphers(Ciphers { gcmp256: true });
    for policy in [JoinPolicy::ANY, JoinPolicy::WPA3_ONLY, JoinPolicy::PSK_ONLY, gcmp] {
        let _ = select(&ap, h2e, policy);
    }
    // A network saved as WPA3 is never joined without SAE on offer.
    if !ap.akm_sae {
        assert!(select(&ap, h2e, JoinPolicy::WPA3_ONLY).is_err());
    }
}

fn mgmt(frame: &[u8]) {
    if let Some(b) = parse_beacon(frame) {
        assert!(b.ssid.len() <= SSID_LEN_MAX && inside(frame, b.ssid));
        assert_eq!(&b.bssid[..], &frame[16..22]);
    }
    if let Some(tags) = beacon_tags(frame) {
        assert!(inside(frame, tags));
        join(tags);
    }
    if let Some((_, aid)) = parse_assoc_response(frame) {
        assert!(aid <= 0x3FFF);
    }
    if let Some((_, aid)) = parse_reassoc_response(frame) {
        assert!(aid <= 0x3FFF);
    }
    let _ = parse_auth_status(frame);
}

fn key_data(data: &[u8]) {
    let Some(kd) = parse_key_data(data) else { return };
    let KeyData { rsne, rsnxe, gtk, igtk, bigtk, .. } = kd;
    for e in [rsne, rsnxe].into_iter().flatten() {
        assert!(inside(data, e) && e.len() >= 2 && e.len() == 2 + usize::from(e[1]));
    }
    if let Some(g) = gtk {
        assert!(g.key_id <= 3 && inside(data, g.key));
    }
    for k in [igtk, bigtk].into_iter().flatten() {
        assert!(inside(data, k.key));
    }
}

fuzz_target!(|data: &[u8]| {
    let raw = shape(data);
    mgmt(&raw);
    if let Some(k) = parse_eapol(&raw) {
        let n = usize::from(u16::from_be_bytes([raw[97], raw[98]]));
        assert!(k.key_data.len() == n && inside(&raw[HEADER_LEN..], k.key_data));
        key_data(k.key_data);
    }
    key_data(&raw);
});

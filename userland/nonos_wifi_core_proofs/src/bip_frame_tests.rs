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

//! Which frames BIP takes at all, before any MIC (IEEE Std 802.11-2020,
//! 12.5.4): BIP-CMAC refuses a frame marked Protected or Ordered even when
//! its MIC is right over it; BIP-GMAC takes management frames only, reads
//! an HT Control field when Order says one is there and leaves it out of
//! the MIC, and refuses a frame shorter than its header.

use crate::bip_gmac_frames::{deauth, K};
use nonos_wifi_core::bip_gmac::{protect, verify, BipError, BipGmacKey};
use nonos_wifi_core::pmf::{bip_protect, bip_verify};

#[test]
fn bip_cmac_refuses_a_protected_or_ordered_frame_signed_as_such() {
    let igtk = [0x4e; 16];
    let plain = bip_protect(&deauth(), 4, 9, &igtk).unwrap();
    assert!(bip_verify(&plain, &igtk).is_some());
    for bit in [0x40, 0x80] {
        let mut f = deauth();
        f[1] |= bit;
        let signed = bip_protect(&f, 4, 9, &igtk).unwrap();
        assert_eq!(bip_verify(&signed, &igtk), None, "frame control bit {bit:#x}");
    }
}

#[test]
fn bip_gmac_takes_management_frames_only_and_whole_headers() {
    let key = BipGmacKey::new(4, K).unwrap();
    let mut control = deauth();
    control[0] = 0x04;
    assert_eq!(protect(&key, 9, &mut control.clone()), Err(BipError::NotManagement));
    assert_eq!(verify(&key, &control, 0), Err(BipError::NotManagement));
    let short = deauth()[..20].to_vec();
    assert_eq!(protect(&key, 9, &mut short.clone()), Err(BipError::NotManagement));
    assert_eq!(verify(&key, &short, 0), Err(BipError::NotManagement));
}

#[test]
fn bip_gmac_leaves_the_ht_control_field_out_of_the_mic() {
    let key = BipGmacKey::new(4, K).unwrap();
    let mut f = deauth();
    f[1] |= 0x80;
    f.splice(24..24, [0x11, 0x22, 0x33, 0x44]);
    protect(&key, 9, &mut f).unwrap();
    assert_eq!(verify(&key, &f, 0), Ok(9));
    f[25] ^= 0xff;
    assert_eq!(verify(&key, &f, 0), Ok(9), "HT Control changed in flight");
    f[28] ^= 1;
    assert_eq!(verify(&key, &f, 0), Err(BipError::BadMic), "the body changed");
}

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

//! The bounds the EAPOL-Key MIC and the key data unwrap hold: the MIC is
//! checked over the key data the frame announces, so an announcement past
//! the frame's end is refused, however the MIC reads; a CMAC key that is
//! not 16 octets computes no MIC, so none is accepted under it; and key
//! data of more than MAX_BLOCKS blocks, or not whole blocks, is refused,
//! not unwrapped.

use nonos_wifi_core::ccmp::keywrap::{aes_unwrap, MAX_BLOCKS};
use nonos_wifi_core::eapol::mic::{compute_mic_kind, verify_mic_kind, MicKind};
use nonos_wifi_core::eapol::parse::{HEADER_LEN, MIC_LEN, MIC_OFFSET};

const KINDS: [MicKind; 2] = [MicKind::HmacSha1, MicKind::AesCmac];

/// A frame announcing `announced` octets of key data and holding `held`,
/// its MIC computed over every octet it holds.
fn frame(kind: MicKind, kck: &[u8], announced: u16, held: usize) -> Vec<u8> {
    let mut f = vec![0x5a; HEADER_LEN + held];
    f[HEADER_LEN - 2..HEADER_LEN].copy_from_slice(&announced.to_be_bytes());
    let mic = compute_mic_kind(kind, kck, &f);
    f[MIC_OFFSET..MIC_OFFSET + MIC_LEN].copy_from_slice(&mic);
    f
}

#[test]
fn key_data_announced_past_the_frame_is_refused() {
    let kck = [7u8; 16];
    for kind in KINDS {
        assert!(verify_mic_kind(kind, &kck, &frame(kind, &kck, 10, 10)), "{kind:?}");
        assert!(!verify_mic_kind(kind, &kck, &frame(kind, &kck, 11, 10)), "{kind:?}");
        assert!(!verify_mic_kind(kind, &kck, &frame(kind, &kck, u16::MAX, 10)), "{kind:?}");
    }
}

#[test]
fn no_mic_is_accepted_under_a_cmac_key_of_another_length() {
    let mut f = vec![0x5a; HEADER_LEN];
    f[HEADER_LEN - 2..].fill(0);
    f[MIC_OFFSET..MIC_OFFSET + MIC_LEN].fill(0);
    for len in [0, 15, 17, 32] {
        assert_eq!(compute_mic_kind(MicKind::AesCmac, &vec![7; len], &f), [0; MIC_LEN]);
        assert!(!verify_mic_kind(MicKind::AesCmac, &vec![7; len], &f), "{len} octets");
    }
}

#[test]
fn key_data_past_max_blocks_is_refused() {
    let wrapped = vec![0u8; (MAX_BLOCKS + 2) * 8];
    let mut out = vec![0u8; (MAX_BLOCKS + 1) * 8];
    assert_eq!(aes_unwrap(&[1; 16], &wrapped, &mut out), None);
    assert_eq!(out, vec![0u8; (MAX_BLOCKS + 1) * 8], "nothing written");
}

#[test]
fn key_data_not_in_whole_blocks_is_refused() {
    let kek: [u8; 16] = core::array::from_fn(|i| i as u8);
    let hex = "1fa68b0a8112b447aef34bd8fb5a7b829d3e862371d2cfe5";
    let wrapped: Vec<u8> = (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
        .collect();
    let mut out = [0u8; 24];
    assert_eq!(aes_unwrap(&kek, &wrapped, &mut out), Some(16), "RFC 3394 4.1");
    for extra in 1..8 {
        let mut longer = wrapped.clone();
        longer.extend(core::iter::repeat_n(0, extra));
        assert_eq!(aes_unwrap(&kek, &longer, &mut out), None, "{extra} octets over");
    }
}

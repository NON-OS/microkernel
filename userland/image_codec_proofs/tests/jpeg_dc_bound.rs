// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The DC predictor of a baseline JPEG adds each block's difference with no
//! end of its own, and the file chooses both the differences and a 16-bit
//! quantiser. A predictor that runs past the range of a coefficient is held
//! to it, as the progressive path holds it (coef/blocks.rs clamp16), so a
//! hostile file decodes to some picture and does not stop the decoder.

use nonos_toolkit::image::jpeg::bits::BitReader;
use nonos_toolkit::image::jpeg::dht::{parse_dht, HuffmanTable, MAX_HT};
use nonos_toolkit::image::jpeg::dqt::QuantTable;
use nonos_toolkit::image::jpeg::mcu::decode_block;

/// One DC code, `0`, for category 11, and one AC code, `0`, for the end of
/// block.
const DHT: &[u8] = &[
    0x00, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 11, //
    0x10, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x00,
];
/// DC code, eleven ones (+2047), the end of block, then padding.
const BLOCK: &[u8] = &[0x7F, 0xF7, 0xFF, 0xFF];

fn tables() -> (HuffmanTable, HuffmanTable) {
    let mut dc = core::array::from_fn::<_, MAX_HT, _>(|_| HuffmanTable::new());
    let mut ac = core::array::from_fn::<_, MAX_HT, _>(|_| HuffmanTable::new());
    parse_dht(DHT, &mut dc, &mut ac).expect("tables");
    (dc[0].clone(), ac[0].clone())
}

#[test]
fn a_predictor_past_a_coefficient_decodes_and_does_not_overflow() {
    let (dc, ac) = tables();
    let mut qt = QuantTable { present: true, values: [1; 64] };
    qt.values[0] = u16::MAX;
    for start in [40_000, i32::MAX - 1_000, i32::MIN + 1_000] {
        let mut pred = start;
        let mut samples = [0u8; 64];
        let mut br = BitReader::new(BLOCK, 0);
        decode_block(&mut br, &dc, &ac, &qt, &mut pred, &mut samples).expect("a block");
        assert!(samples.iter().all(|&s| s == samples[0]), "a DC-only block is flat");
    }
}

#[test]
fn an_ordinary_block_is_unchanged() {
    let (dc, ac) = tables();
    let qt = QuantTable { present: true, values: [1; 64] };
    let mut pred = 0;
    let mut samples = [0u8; 64];
    let mut br = BitReader::new(BLOCK, 0);
    decode_block(&mut br, &dc, &ac, &qt, &mut pred, &mut samples).expect("a block");
    assert_eq!(pred, 2047);
    assert!(samples.iter().all(|&s| s == samples[0]));
}

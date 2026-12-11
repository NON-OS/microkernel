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
//! Tide reads the kernel hwcap words only from a whole start header, and
//! declares ArmDot and ArmSme exactly from the bits that show them.

use crate::hwcap_words::{
    arm_classes, caps, END, HWCAP2_SME, HWCAP2_SME_I8I32, HWCAP_ASIMDDP, MAGIC,
};

fn argv(words: &[&[u8]]) -> Vec<u8> {
    words.join(&0u8)
}

#[test]
fn a_whole_header_gives_its_words() {
    // As the kernel puts them: hwcap and hwcap2 right after the magic word.
    let a =
        argv(&[MAGIC, b"hwcap=3fbff7fb", b"hwcap2=18008e181", b"cwd=/home", END, b"prog", b"-x"]);
    assert_eq!(caps(&a), Some((0x3fbf_f7fb, 0x1_8008_e181)));
    // No hwcap2 word: none of its features.
    assert_eq!(caps(&argv(&[MAGIC, b"hwcap=100000", END])), Some((0x10_0000, 0)));
}

#[test]
fn no_header_or_no_claim_keeps_neon() {
    let cases: [&[&[u8]]; 6] = [
        &[b"prog", b"hwcap=ffffffff"],            // no header: plain arguments
        &[],                                      // no argv at all
        &[MAGIC, b"hwcap=ffffffff", b"cwd=/"],    // no end word
        &[MAGIC, b"cwd=/", END, b"hwcap=1"],      // no hwcap word in the header
        &[b"\x01nonos-start/2", b"hwcap=1", END], // another header
        &[MAGIC, b"hwcap=0xff", END],             // not lowercase hex without prefix
    ];
    for words in cases {
        assert_eq!(caps(&argv(words)), None, "{words:?}");
    }
    for bad in [&b"hwcap=FF"[..], b"hwcap=", b"hwcap=1ffffffffffffffff", b"hwcap=-1"] {
        assert_eq!(caps(&argv(&[MAGIC, bad, END])), None, "{bad:?}");
    }
    // The argument of a program after the header is not read.
    assert_eq!(caps(&argv(&[MAGIC, b"hwcap=0", END, b"hwcap=100000"])), Some((0, 0)));
}

#[test]
fn the_bits_choose_the_classes() {
    let both = HWCAP2_SME | HWCAP2_SME_I8I32;
    assert_eq!(arm_classes((HWCAP_ASIMDDP, 0)), (true, false));
    assert_eq!(arm_classes((0, both)), (false, true));
    assert_eq!(arm_classes((HWCAP_ASIMDDP, both)), (true, true));
    // SME without its int8 outer products is not the SME class.
    assert_eq!(arm_classes((0, HWCAP2_SME)), (false, false));
    assert_eq!(arm_classes((0, HWCAP2_SME_I8I32)), (false, false));
    assert_eq!(arm_classes((!HWCAP_ASIMDDP, !both)), (false, false));
}

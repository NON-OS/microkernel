// NONOS Operating System (AGPL-3.0-or-later)
//! The suit header's fields, each read as `rtw89_fw_hdr_parser_v0` reads
//! it, on suits built here: only format 0 is taken, and only with at
//! least one section; a dynamic header is taken only when its own length
//! word agrees; a checksummed section carries eight octets more, a
//! security section 512 per signature after the sections; and the
//! download address keeps its low 29 bits.

use crate::fw::header::parse;

/// A suit of `secs` (length, checksummed, signatures), dynamic header of
/// `dynamic` octets when some, the format octet `format`.
fn suit(secs: &[(u32, bool, u32)], dynamic: Option<usize>, format: u8) -> Vec<u8> {
    let base = 32 + 16 * secs.len();
    let hdr_len = base + dynamic.unwrap_or(0);
    let mut h = vec![0u8; hdr_len];
    let put =
        |h: &mut Vec<u8>, w: usize, v: u32| h[4 * w..4 * w + 4].copy_from_slice(&v.to_le_bytes());
    put(&mut h, 3, u32::from(format) << 24 | (hdr_len as u32 & 0xff) << 16);
    put(&mut h, 6, (secs.len() as u32) << 8);
    if let Some(d) = dynamic {
        put(&mut h, 7, 1 << 16);
        put(&mut h, base / 4, d as u32);
    }
    let mut tail = 0;
    for (i, &(len, sum, sigs)) in secs.iter().enumerate() {
        let kind = if sigs > 0 { 9 } else { 0 };
        put(&mut h, 8 + 4 * i, 0xe010_0000 + i as u32);
        put(&mut h, 9 + 4 * i, len | kind << 24 | u32::from(sum) << 28);
        put(&mut h, 10 + 4 * i, sigs);
        tail += len as usize + if sum { 8 } else { 0 } + 512 * sigs as usize;
    }
    h.resize(hdr_len + tail, 0x5a);
    h
}

#[test]
fn only_format_zero_with_a_section_is_taken() {
    assert!(parse(&suit(&[(16, false, 0)], None, 0)).is_some());
    assert_eq!(parse(&suit(&[(16, false, 0)], None, 1)), None, "format 1");
    assert_eq!(parse(&suit(&[], None, 0)), None, "no sections");
}

#[test]
fn a_dynamic_header_is_taken_only_when_its_length_agrees() {
    let good = suit(&[(16, false, 0)], Some(12), 0);
    let h = parse(&good).expect("a dynamic header of 12");
    assert_eq!((h.sent_len, h.sections[0].offset), (48, 60), "sent without it");
    let mut wrong = good.clone();
    wrong[48] = 8;
    assert_eq!(parse(&wrong), None, "its length word disagrees");
}

#[test]
fn checksums_and_signatures_are_counted_into_the_suit() {
    let h = parse(&suit(&[(16, true, 0), (20, false, 0)], None, 0)).expect("checksummed");
    assert_eq!((h.sections[0].len, h.sections[1].offset), (24, 64 + 24));
    let signed = suit(&[(16, false, 2), (20, false, 0)], None, 0);
    let h = parse(&signed).expect("two signatures");
    assert_eq!(h.sections[1].offset + h.sections[1].len + 1024, signed.len());
    assert_eq!(parse(&signed[..signed.len() - 512]), None, "a signature short");
}

#[test]
fn the_download_address_keeps_its_low_29_bits() {
    let h = parse(&suit(&[(16, false, 0), (8, false, 0)], None, 0)).unwrap();
    assert_eq!((h.sections[0].dladdr, h.sections[1].dladdr), (0x0010_0000, 0x0010_0001));
}

// NONOS Operating System (AGPL-3.0-or-later)
//! MkTpmVendor parse of TPM2_GetCapability: the eight properties from
//! TPM_PT_MANUFACTURER in order, and nothing else, out of any answer.

use super::vendor_parse::{parse, COUNT, TPM_CAP_TPM_PROPERTIES, TPM_PT_MANUFACTURER};

/// A success response with `count` declared and `pairs` written.
fn answer(cap: u32, count: u32, pairs: &[(u32, u32)]) -> Vec<u8> {
    let mut r = vec![0x80, 0x01, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    r.extend_from_slice(&cap.to_be_bytes());
    r.extend_from_slice(&count.to_be_bytes());
    for (p, v) in pairs {
        r.extend_from_slice(&p.to_be_bytes());
        r.extend_from_slice(&v.to_be_bytes());
    }
    let len = r.len() as u32;
    r[2..6].copy_from_slice(&len.to_be_bytes());
    r
}

fn honest() -> Vec<(u32, u32)> {
    (0..COUNT as u32).map(|i| (TPM_PT_MANUFACTURER + i, 0x4946_5800 + i)).collect()
}

#[test]
fn the_honest_answer_reads_in_order() {
    let want: Vec<u32> = (0..COUNT as u32).map(|i| 0x4946_5800 + i).collect();
    assert_eq!(parse(&answer(TPM_CAP_TPM_PROPERTIES, 8, &honest())).map(|v| v.to_vec()), Some(want.clone()));
    let mut more = honest();
    more.push((TPM_PT_MANUFACTURER + 8, 7));
    assert_eq!(parse(&answer(TPM_CAP_TPM_PROPERTIES, 9, &more)).map(|v| v.to_vec()), Some(want));
}

#[test]
fn every_cut_every_count_and_every_property_moved_is_refused() {
    let full = answer(TPM_CAP_TPM_PROPERTIES, 8, &honest());
    for cut in 0..full.len() {
        assert_eq!(parse(&full[..cut]), None, "cut {cut}");
    }
    for count in 0..8 {
        assert_eq!(parse(&answer(TPM_CAP_TPM_PROPERTIES, count, &honest())), None, "count {count}");
    }
    assert_eq!(parse(&answer(5, 8, &honest())), None, "another capability");
    for i in 0..COUNT {
        for wrong in [0, TPM_PT_MANUFACTURER - 1, TPM_PT_MANUFACTURER + 8, TPM_PT_MANUFACTURER + ((i as u32 + 1) % 8)] {
            let mut pairs = honest();
            if wrong == pairs[i].0 {
                continue;
            }
            pairs[i].0 = wrong;
            assert_eq!(parse(&answer(TPM_CAP_TPM_PROPERTIES, 8, &pairs)), None, "slot {i} property {wrong:#x}");
        }
    }
}

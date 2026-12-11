// NONOS Operating System (AGPL-3.0-or-later)
//! ADT refusals: nesting past `MAX_DEPTH` and counts past the blob, and
//! thousands of randomly corrupted trees read without a panic.

use super::*;

#[test]
fn nesting_past_the_limit_is_refused() {
    let mut deep = node("leaf", vec![], vec![]);
    for _ in 0..=MAX_DEPTH {
        deep = node("n", vec![], vec![deep]);
    }
    let mut out = Vec::new();
    write(&deep, &mut out);
    assert_eq!(Adt::new(&out).err(), Some(AdtError::TooLarge));
    let mut ok = node("leaf", vec![], vec![]);
    for _ in 0..MAX_DEPTH {
        ok = node("n", vec![], vec![ok]);
    }
    let mut out = Vec::new();
    write(&ok, &mut out);
    assert!(Adt::new(&out).is_ok());
}

#[test]
fn counts_beyond_the_blob_are_refused() {
    let mut blob = m5();
    blob[0..4].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(Adt::new(&blob).is_err());
    let mut blob = m5();
    blob[4..8].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(Adt::new(&blob).is_err());
    let mut blob = m5();
    let name = blob.windows(4).position(|w| w == b"name").unwrap();
    blob[name + 32..name + 36].copy_from_slice(&0x7fff_ff00u32.to_le_bytes());
    assert_eq!(Adt::new(&blob).err(), Some(AdtError::Truncated));
}

#[test]
fn corrupted_trees_never_panic() {
    let blob = m5();
    let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    for _ in 0..20_000 {
        let mut t = blob.clone();
        for _ in 0..(next() % 4 + 1) {
            let at = (next() as usize) % t.len();
            t[at] = next() as u8;
        }
        if let Ok(adt) = Adt::new(&t) {
            for path in ["/chosen", "/arm-io/aic", "/arm-io/pmgr", "/cpus"] {
                if let Some(n) = adt.path(path) {
                    let _ = n.props().count();
                    let _ = n.children().count();
                    let _ = n.u64("dram-base");
                }
                if let Some(l) = Lineage::<8>::of(&adt, path) {
                    let _ = l.reg(0);
                    let _ = l.reg(1);
                }
            }
        }
    }
}

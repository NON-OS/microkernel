// NONOS Operating System (AGPL-3.0-or-later)
//! Core start plans: RVBAR, then cluster and core start bits; a locked RVBAR
//! left alone, shared system bits, and bad entries, dies, cores, SoCs refused.

use super::*;

#[test]
fn a_p_core_is_started_through_its_cluster() {
    let m = m5();
    let p0 = m.cpus[1].unwrap();
    let w = writes(&m, &p0, ENTRY, 0).unwrap();
    assert_eq!(
        w,
        [
            Some(Write::U64 { at: 0x2_1105_0000, value: ENTRY }),
            Some(Write::U32 { at: START + 0x4, value: 1 << 4 }),
            Some(Write::U32 { at: START + 0x8 + 4, value: 1 << 0 }),
        ]
    );
}

#[test]
fn an_rvbar_locked_to_the_entry_is_left_alone() {
    let m = m5();
    let e0 = m.cpus[0].unwrap();
    let w = writes(&m, &e0, ENTRY, ENTRY | RVBAR_LOCK).unwrap();
    assert_eq!(w[0], None);
    assert_eq!(w[1], Some(Write::U32 { at: START + 0x4, value: 1 << 0 }));
    assert_eq!(w[2], Some(Write::U32 { at: START + 0x8, value: 1 << 0 }));
    assert_eq!(
        writes(&m, &e0, ENTRY, (ENTRY + 0x1000) | RVBAR_LOCK),
        Err(StartError::LockedElsewhere)
    );
    // An unlocked RVBAR holding something else is simply overwritten.
    assert!(writes(&m, &e0, ENTRY, ENTRY + 0x1000).unwrap()[0].is_some());
}

#[test]
fn a_six_core_cluster_shares_system_bits_with_the_next() {
    let m = m5();
    let mut e4 = m.cpus[0].unwrap();
    e4.core = 4;
    let p0 = m.cpus[1].unwrap();
    let bit = |c| match writes(&m, &c, ENTRY, 0).unwrap()[1] {
        Some(Write::U32 { value, .. }) => value,
        _ => unreachable!(),
    };
    assert_eq!(bit(e4), bit(p0), "as m1n1 writes it on the M4 and M5");
    // Their start bits stay apart, in their own clusters' registers.
    let start = |c| writes(&m, &c, ENTRY, 0).unwrap()[2];
    assert_ne!(start(e4), start(p0));
}

#[test]
fn what_cannot_be_started_safely_is_refused() {
    let mut m = m5();
    let e0 = m.cpus[0].unwrap();
    assert_eq!(writes(&m, &e0, ENTRY + 0x800, 0), Err(StartError::BadEntry));
    assert_eq!(writes(&m, &e0, 1 << 48, 0), Err(StartError::BadEntry));
    let mut far = e0;
    far.die = 1;
    assert_eq!(writes(&m, &far, ENTRY, 0), Err(StartError::MultiDie));
    let mut odd = e0;
    odd.cluster = 7;
    odd.core = 4;
    assert_eq!(writes(&m, &odd, ENTRY, 0), Err(StartError::BadCore));
    m.chip = 0x9999;
    assert_eq!(writes(&m, &e0, ENTRY, 0), Err(StartError::UnknownSoc));
}

#[test]
fn start_registers_past_the_top_of_the_address_space_are_refused() {
    let mut m = m5();
    let p0 = m.cpus[1].unwrap();
    // The last start register, of cluster 7, ends 0x28 into the block.
    for below in [0, 4, 0x27] {
        m.pmgr.0 = u64::MAX - 0x3_4000 - below;
        assert_eq!(writes(&m, &p0, ENTRY, 0), Err(StartError::UnknownSoc), "{below:#x}");
    }
    m.pmgr.0 = u64::MAX - 0x3_4000 - 0x28;
    assert!(writes(&m, &p0, ENTRY, 0).is_err(), "a base off a register");
    m.pmgr.0 = u64::MAX - 0x3_4000 - 0x2b;
    assert!(writes(&m, &p0, ENTRY, 0).is_ok());
}

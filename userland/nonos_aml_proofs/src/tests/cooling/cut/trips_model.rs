// NONOS Operating System (AGPL-3.0-or-later)
//! What one read of the trips should give, from the runs it made (the log)
//! and the trips believed before, by the model in `mod.rs`.

use super::reader::{believed, Log};
use crate::namespace::Id;
use crate::thermal::{sane, Trips, UNREAD_AC, UNREAD_CRT, UNREAD_HOT, UNREAD_PSV, UNREAD_TZP};
use crate::thermal::{ABSURD_CRT, ABSURD_HOT, ACTIVE_DEFAULT_MC, PASSIVE_DEFAULT_MC};
use crate::thermal::{REFUSED_AC, REFUSED_PSV};

/// The model's refusal of a cooling trip: it finished with an integer
/// outside 2232 to 4231 tenths of a kelvin, -50 to 150 °C.
fn refused(ran: Option<Option<u64>>) -> bool {
    ran.flatten().is_some_and(|v| !(2232..=4231).contains(&v))
}

/// The trips the model believes, the objects in `SEGS` order (None when
/// the zone has none).
pub fn want(log: &Log, ids: &[Option<Id>], prev: &Trips) -> Trips {
    let run = |i: usize| ids[i].map(|id| log.iter().find(|r| r.0 == id).map(|r| r.1));
    let mut bits = 0u16;
    let mut temp = |i: usize, was: Option<i32>, bit: u16| {
        let ran = run(i)?.expect("a trip there is read");
        believed(ran).or_else(|| {
            bits |= bit;
            was
        })
    };
    let crt = temp(1, prev.critical, UNREAD_CRT);
    let (hot, psv_read) = (temp(2, prev.hot, UNREAD_HOT), temp(3, prev.passive_read, UNREAD_PSV));
    let (hot, order) = sane(crt, hot, psv_read);
    // A refused _PSV stands in as the one before, else the default; the order
    // rule above still saw it as read.
    let mut refusals = 0u16;
    // _CRT and _HOT at a temperature no machine reaches: a bit for the log.
    for (i, bit) in [(1, ABSURD_CRT), (2, ABSURD_HOT)] {
        if run(i).flatten().is_some_and(refused) {
            refusals |= bit;
        }
    }
    let psv = if run(3).flatten().is_some_and(refused) {
        refusals |= REFUSED_PSV;
        prev.passive.or(Some(PASSIVE_DEFAULT_MC))
    } else {
        psv_read
    };
    // The levels fall from _AC0; one absent, warmer, or unread with none
    // kept ends them, and the ones after it are not read at all.
    let mut active: Vec<i32> = Vec::new();
    for x in 0..2 {
        let level = if run(4 + x).flatten().is_some_and(refused) {
            refusals |= REFUSED_AC;
            let below = active.last().copied().unwrap_or(i32::MAX);
            prev.active.get(x).copied().or(Some(ACTIVE_DEFAULT_MC.min(below)))
        } else {
            temp(4 + x, prev.active.get(x).copied(), UNREAD_AC)
        };
        match level {
            Some(t) if active.last().is_none_or(|p| t <= *p) => active.push(t),
            _ => {
                assert!(x == 1 || run(5).is_none_or(|r| r.is_none()), "read past the end");
                break;
            }
        }
    }
    // _TZP is any integer; anything else keeps the period before.
    let polling = run(6).map(|r| match r.expect("_TZP read") {
        Some(Some(v)) => Some(v),
        _ => {
            bits |= UNREAD_TZP;
            prev.polling
        }
    });
    let polling = polling.flatten();
    // A refused _PSV is said as refused, not as unread.
    if refusals & REFUSED_PSV != 0 {
        bits &= !UNREAD_PSV;
    }
    bits |= refusals;
    let faults = u16::from(order) | bits;
    Trips { critical: crt, hot, passive: psv, passive_read: psv_read, active, polling, faults }
}

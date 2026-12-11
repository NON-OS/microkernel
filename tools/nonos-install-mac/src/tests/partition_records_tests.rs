// NONOS Operating System (AGPL-3.0-or-later)
//! What partition reads before it changes anything, beyond the disks: the
//! two copies of the install record, and an area on record with no store;
//! and a partition list missing what it is read for. Each stops the run
//! with nothing resized, added or recorded.

use super::fixture::*;
use super::flow_tests::REC;
use crate::flow::Stop;
use crate::flow_partition::partition;
use crate::guard::Refusal;
use crate::record::{render, Record};
use crate::records::ROOT_RECORD;

const NOW: u64 = 1_796_472_000;

fn changed_nothing(mac: &Recorded) -> bool {
    !mac.ran.iter().any(|c| c.contains("resizeContainer") || c.contains("addPartition"))
}

#[test]
fn two_copies_of_the_record_that_differ_or_one_alone_stop_partition() {
    let boot =
        Record { boot: Some("B0B0B0B0-0000-4000-8000-000000000001".into()), ..Default::default() };
    let mut differ = Recorded::m5();
    differ.put_record(REC, render(&boot));
    differ.files.insert(REC.into(), render(&Record::default()).into_bytes());
    assert_eq!(partition(&mut differ, REC, NOW), Err(Stop::Refused(Refusal::RecordsDiffer)));
    assert!(changed_nothing(&differ));
    let mut alone = Recorded::m5();
    alone.put_record(REC, render(&boot));
    alone.files.remove(ROOT_RECORD);
    assert_eq!(partition(&mut alone, REC, NOW), Err(Stop::Refused(Refusal::RecordsDiffer)));
    assert!(changed_nothing(&alone));
}

#[test]
fn an_area_on_record_with_no_store_stops_partition() {
    for r in [
        Record { boot: Some("B0B0B0B0-0000-4000-8000-000000000001".into()), ..Default::default() },
        Record { data: Some("D0D0D0D0-0000-4000-8000-000000000001".into()), ..Default::default() },
    ] {
        let mut mac = Recorded::m5();
        mac.put_record(REC, render(&r));
        assert_eq!(
            partition(&mut mac, REC, NOW),
            Err(Stop::Refused(Refusal::AlreadyThere(REC.into())))
        );
        assert!(changed_nothing(&mac));
    }
}

#[test]
fn a_partition_list_missing_a_key_stops_before_any_change() {
    for key in ["DeviceIdentifier", "Size", "Content", "DiskUUID"] {
        let mut mac = Recorded::m5();
        mac.disk_list_without = Some(key);
        assert!(matches!(partition(&mut mac, REC, NOW), Err(Stop::Unreadable(_))), "{key}");
        assert!(changed_nothing(&mac), "{key}");
    }
}

// NONOS Operating System (AGPL-3.0-or-later)
//! The messages of RTKit: every message this side builds reads back as what it
//! says; the version is the highest both speak or none; the endpoint map
//! gathers every announced endpoint and no other; buffer replies never
//! name a device address past the 42 bits the field holds; and any two
//! mailbox words read without a panic.

use crate::apple::rtkit::*;
use crate::apple::rtkit_endpoints::*;
use crate::apple::rtkit_system::*;

#[test]
fn a_second_word_of_0x100_or_more_is_not_a_message() {
    assert_eq!(from_words(7, 0x20), Some(Message { endpoint: 0x20, payload: 7 }));
    assert_eq!(from_words(7, 0xff), Some(Message { endpoint: 0xff, payload: 7 }));
    assert_eq!(from_words(7, 0x100), None);
    assert_eq!(from_words(7, u32::MAX), None);
    let m = Message { endpoint: 3, payload: u64::MAX };
    assert_eq!(from_words(to_words(m).0, to_words(m).1), Some(m));
}

#[test]
fn hello_is_answered_with_the_highest_version_both_speak() {
    assert_eq!(negotiate(11, 12), Some(12));
    assert_eq!(negotiate(11, 11), Some(11));
    assert_eq!(negotiate(9, 14), Some(12));
    assert_eq!(negotiate(12, 14), Some(12));
    assert_eq!(negotiate(13, 14), None, "only newer than this side speaks");
    assert_eq!(negotiate(5, 10), None, "only older");
    assert_eq!(negotiate(12, 11), None, "a range upside down");
    let hello = (1u64 << 52) | (12 << 16) | 11;
    assert_eq!(mgmt(hello), Mgmt::Hello { min: 11, max: 12 });
    let ack = hello_ack(12);
    assert_eq!(
        (ack.endpoint, ack.payload >> 52, ack.payload & 0xffff_ffff),
        (ep::MGMT, 2, (12 << 16) | 12)
    );
}

#[test]
fn the_management_messages_this_side_sends_carry_what_they_say() {
    let p = |m: Message| (m.endpoint, m.payload >> 52);
    assert_eq!(p(iop_power(power::INIT)), (ep::MGMT, 6));
    assert_eq!(iop_power(power::INIT).payload & 0xffff, 0x220);
    assert_eq!(p(ap_power(power::ON)), (ep::MGMT, 0xb));
    assert_eq!(mgmt(ap_power(power::QUIESCED).payload), Mgmt::ApPower(power::QUIESCED));
    let start = start_endpoint(0x20);
    assert_eq!(
        (p(start), (start.payload >> 32) & 0xff, start.payload & 2),
        ((ep::MGMT, 5), 0x20, 2)
    );
    let more = epmap_reply(3, false);
    assert_eq!(
        (p(more), (more.payload >> 32) & 7, more.payload & 1, more.payload >> 51 & 1),
        ((0, 8), 3, 1, 0)
    );
    let last = epmap_reply(7, true);
    assert_eq!((last.payload & 1, last.payload >> 51 & 1), (0, 1));
}

#[test]
fn the_endpoint_map_holds_every_announced_endpoint_and_no_other() {
    let mut map = Endpoints::default();
    let pages = [(0u8, 0b1_0001_1111u32, false), (1, 1, false), (7, 1 << 31, true)];
    for (base, bitmap, last) in pages {
        let msg =
            (8u64 << 52) | (u64::from(base) << 32) | u64::from(bitmap) | (u64::from(last) << 51);
        let Mgmt::EpMap { base, bitmap, last: l } = mgmt(msg) else { panic!() };
        assert_eq!(l, last);
        map.add(base, bitmap);
    }
    let got: Vec<u8> = map.iter().collect();
    assert_eq!(got, [0, 1, 2, 3, 4, 8, 32, 255]);
    map.add(8, u32::MAX);
    assert_eq!(map.iter().count(), 8, "a base past 7 adds nothing");
}

#[test]
fn system_messages_are_read_only_on_their_own_endpoints() {
    let req = Message { endpoint: ep::CRASHLOG, payload: (1 << 52) | (4 << 44) | 0xa_0000_1000 };
    assert_eq!(system(req), Some(System::BufferRequest { pages: 4, iova: 0xa_0000_1000 }));
    let high = Message { endpoint: ep::IOREPORT, payload: (1 << 52) | (1 << 44) | (0xfff << 32) };
    assert_eq!(system(high), Some(System::BufferRequest { pages: 1, iova: 0xfff << 32 }), "43:0");
    // Entries in 7:0 and the message size in 31:24; the bits between are not theirs.
    let init =
        Message { endpoint: ep::SYSLOG, payload: (8 << 52) | (0x80 << 24) | (0xab << 8) | 64 };
    assert_eq!(system(init), Some(System::SyslogInit { entries: 64, msg_size: 0x80 }));
    assert_eq!(entry_size(0x80), 0xa0);
    let entry = Message { endpoint: ep::SYSLOG, payload: (5 << 52) | 9 };
    assert_eq!(system(entry), Some(System::SyslogEntry { index: 9 }));
    assert_eq!(syslog_ack(9), entry);
    for t in [0x8u64, 0xc] {
        let m = Message { endpoint: ep::IOREPORT, payload: (t << 52) | 0x1234 };
        assert_eq!(system(m), Some(System::Echo), "I/O report type {t:#x}");
    }
    assert_eq!(system(Message { endpoint: ep::DEBUG, payload: 1 << 52 }), Some(System::Other(1)));
    assert_eq!(system(Message { endpoint: ep::MGMT, payload: 1 << 52 }), None);
    assert_eq!(system(Message { endpoint: 0x20, payload: 1 << 52 }), None);
}

#[test]
fn the_os_log_counts_its_size_in_bytes_and_its_address_in_pages() {
    let req = Message { endpoint: ep::OSLOG, payload: (1 << 56) | (0x8000 << 36) | 0x12345 };
    assert_eq!(
        system(req),
        Some(System::OslogBufferRequest { bytes: 0x8000, iova: 0x12345 * PAGE })
    );
    assert_eq!(oslog_reply(0x8000, 0x12345 * PAGE), Some(req));
    assert_eq!(oslog_reply(0x8000, 0x1001), None, "not page aligned");
    assert_eq!(oslog_reply(1 << 20, 0), None, "a size past 55:36");
    assert_eq!(oslog_reply(1, (1 << 36) * PAGE), None, "an address past 35:0");
    let other = Message { endpoint: ep::OSLOG, payload: 2 << 56 };
    assert_eq!(system(other), Some(System::Other(2)));
}

#[test]
fn a_buffer_reply_never_names_an_address_past_its_field() {
    let r = buffer_reply(ep::IOREPORT, 2, 0x1_0000_0000).unwrap();
    assert_eq!(system(r), Some(System::BufferRequest { pages: 2, iova: 0x1_0000_0000 }));
    assert_eq!(
        buffer_reply(ep::IOREPORT, 1, IOVA_LIMIT - PAGE).map(|m| m.endpoint),
        Some(ep::IOREPORT)
    );
    assert_eq!(buffer_reply(ep::IOREPORT, 2, IOVA_LIMIT - PAGE), None);
    assert_eq!(buffer_reply(ep::IOREPORT, 1, IOVA_LIMIT), None);
    assert_eq!(buffer_reply(ep::IOREPORT, 1, 0x1001), None, "not page aligned");
    assert_eq!(buffer_reply(ep::IOREPORT, 255, u64::MAX - 10), None);
}

/// Any two mailbox words: read, classified and, where they are a buffer
/// request, answered, without a panic; an answer always reads back as the
/// request it answers.
#[test]
fn any_mailbox_words_are_read_safely() {
    let mut x = 0x2545_f491_4f6c_dd1du64;
    let mut next = || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x
    };
    for _ in 0..200_000 {
        let (payload, second) = (next(), (next() % 0x180) as u32);
        let Some(m) = from_words(payload, second) else {
            assert!(second >= 0x100);
            continue;
        };
        let _ = mgmt(m.payload);
        if let Some(System::BufferRequest { pages, iova }) = system(m) {
            if let Some(r) = buffer_reply(m.endpoint, pages, iova & !(PAGE - 1)) {
                assert!((r.payload & (IOVA_LIMIT - 1)) + u64::from(pages) * PAGE <= IOVA_LIMIT);
                assert_eq!(
                    system(r),
                    Some(System::BufferRequest { pages, iova: iova & !(PAGE - 1) })
                );
            }
        }
        if let Mgmt::Hello { min, max } = mgmt(m.payload) {
            if let Some(v) = negotiate(min, max) {
                assert!((VERSION_MIN..=VERSION_MAX).contains(&v) && min <= v && v <= max);
            }
        }
    }
}

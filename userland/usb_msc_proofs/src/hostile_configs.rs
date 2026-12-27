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

//! Configuration descriptors a hostile or broken device might send, each
//! named for what it does: lengths that are zero, cut short or run past
//! the total, totals of nothing or of 64 KiB, records that repeat to the
//! end of the buffer, and interfaces of every class a stick is not. Only
//! the two named `good-` are sticks. A walk of any of them must end, read
//! nothing past the bytes it was given, and bind nothing that is not
//! there; the stick, HID, hub, network, camera and xHCI proofs read the
//! same set.

/// The length the long cases fill to and the walks here read at most: one
/// byte of length, under what any class driver reads of a configuration.
pub const READ_CAP: usize = 255;

/// A configuration header naming `total` bytes and `interfaces`.
fn header(total: u16, interfaces: u8) -> Vec<u8> {
    let [lo, hi] = total.to_le_bytes();
    vec![9, 0x02, lo, hi, interfaces, 1, 0, 0x80, 50]
}

fn iface(number: u8, alt: u8, endpoints: u8, class: u8, sub: u8, proto: u8) -> Vec<u8> {
    vec![9, 0x04, number, alt, endpoints, class, sub, proto, 0]
}

fn ep(address: u8, attributes: u8, max_packet: u16, interval: u8) -> Vec<u8> {
    let [lo, hi] = max_packet.to_le_bytes();
    vec![7, 0x05, address, attributes, lo, hi, interval]
}

/// A SuperSpeed companion with `burst`, and streams as 2^`streams`.
fn companion(burst: u8, streams: u8) -> Vec<u8> {
    vec![6, 0x30, burst, streams, 0, 0]
}

/// The UAS pipe usage descriptor naming pipe `id` (1 command, 2 status,
/// 3 data in, 4 data out).
fn pipe(id: u8) -> Vec<u8> {
    vec![4, 0x24, id, 0]
}

const BULK: u8 = 0x02;
const INTERRUPT: u8 = 0x03;

/// `records` behind a header whose total is their real length.
fn config(records: &[Vec<u8>]) -> Vec<u8> {
    let body: Vec<u8> = records.concat();
    let interfaces = records.iter().filter(|r| r.get(1) == Some(&0x04)).count() as u8;
    let mut out = header((9 + body.len()) as u16, interfaces);
    out.extend(body);
    out
}

/// `records` behind a header that names `total` whatever they hold.
fn config_total(total: u16, records: &[Vec<u8>]) -> Vec<u8> {
    let mut out = config(records);
    out[2..4].copy_from_slice(&total.to_le_bytes());
    out
}

fn bot_interface() -> Vec<Vec<u8>> {
    vec![iface(0, 0, 2, 0x08, 0x06, 0x50), ep(0x81, BULK, 512, 0), ep(0x02, BULK, 512, 0)]
}

/// `iface` repeated with its two endpoints until the read cap is full.
fn repeated(class: u8, sub: u8, proto: u8, each: u8) -> Vec<u8> {
    let mut records = Vec::new();
    let mut size = 9;
    let mut n = 0u8;
    while size + 9 + 14 <= READ_CAP {
        records.push(iface(n, 0, 2, class, sub, proto));
        records.push(ep(0x81 | (n & 0x0E), each, 64, 1));
        records.push(ep(0x01 | (n & 0x0E), each, 64, 1));
        size += 23;
        n = n.wrapping_add(1);
    }
    config(&records)
}

pub struct Case {
    pub name: &'static str,
    pub bytes: Vec<u8>,
}

pub fn cases() -> Vec<Case> {
    let mut out = Vec::new();
    let mut add = |name: &'static str, bytes: Vec<u8>| out.push(Case { name, bytes });
    let bot = bot_interface();

    add("good-bot-stick", config(&bot));
    add(
        "good-uas-stick",
        config(&[
            iface(0, 0, 4, 0x08, 0x06, 0x62),
            ep(0x01, BULK, 512, 0),
            pipe(1),
            ep(0x82, BULK, 512, 0),
            pipe(2),
            ep(0x83, BULK, 512, 0),
            pipe(3),
            ep(0x04, BULK, 512, 0),
            pipe(4),
        ]),
    );

    // The header.
    add("empty", Vec::new());
    add("one-byte", vec![9]);
    add("header-cut-short", header(9, 0)[..8].to_vec());
    add("not-a-configuration", {
        let mut c = config(&bot);
        c[1] = 0x01;
        c
    });
    add("total-zero", config_total(0, &bot));
    add("total-shorter-than-the-header", config_total(8, &bot));
    add("total-short-of-its-records", config_total(20, &bot));
    add("total-past-the-bytes-sent", config_total(200, &bot));
    add("total-of-64-KiB", config_total(0xFFFF, &bot));
    add("header-only", header(9, 1));

    // Records whose own lengths lie.
    add("record-of-length-zero", config_total(9 + 23 + 2, &[bot.concat(), vec![0, 0x05]]));
    add("record-of-length-one", config_total(9 + 23 + 2, &[bot.concat(), vec![1, 0x05]]));
    add("record-runs-past-the-total", {
        let mut c = config(&bot);
        c[9 + 9] = 40;
        c
    });
    add("zero-length-first-record", config_total(9 + 23, &[vec![0; 23]]));
    add("interface-cut-to-eight-bytes", {
        let mut i = iface(0, 0, 2, 0x08, 0x06, 0x50);
        i.truncate(8);
        i[0] = 8;
        config(&[i, ep(0x81, BULK, 512, 0), ep(0x02, BULK, 512, 0)])
    });
    add("endpoints-cut-to-six-bytes", {
        let cut = |mut e: Vec<u8>| {
            e.truncate(6);
            e[0] = 6;
            e
        };
        config(&[
            iface(0, 0, 2, 0x08, 0x06, 0x50),
            cut(ep(0x81, BULK, 512, 0)),
            cut(ep(0x02, BULK, 512, 0)),
        ])
    });

    // A stick's interface that is not one to bind.
    add(
        "endpoints-before-any-interface",
        config(&[ep(0x81, BULK, 512, 0), ep(0x02, BULK, 512, 0)]),
    );
    add("bulk-in-only", config(&[iface(0, 0, 1, 0x08, 0x06, 0x50), ep(0x81, BULK, 512, 0)]));
    add("bulk-out-only", config(&[iface(0, 0, 1, 0x08, 0x06, 0x50), ep(0x02, BULK, 512, 0)]));
    add(
        "two-bulk-in-no-out",
        config(&[iface(0, 0, 2, 0x08, 0x06, 0x50), ep(0x81, BULK, 512, 0), ep(0x82, BULK, 512, 0)]),
    );
    add(
        "interrupt-not-bulk",
        config(&[
            iface(0, 0, 2, 0x08, 0x06, 0x50),
            ep(0x81, INTERRUPT, 64, 1),
            ep(0x02, INTERRUPT, 64, 1),
        ]),
    );
    add(
        "bulk-on-the-control-endpoint",
        config(&[iface(0, 0, 2, 0x08, 0x06, 0x50), ep(0x80, BULK, 512, 0), ep(0x00, BULK, 512, 0)]),
    );
    add(
        "bulk-in-on-the-control-endpoint",
        config(&[iface(0, 0, 2, 0x08, 0x06, 0x50), ep(0x80, BULK, 512, 0), ep(0x02, BULK, 512, 0)]),
    );
    add(
        "bulk-out-on-the-control-endpoint",
        config(&[iface(0, 0, 2, 0x08, 0x06, 0x50), ep(0x81, BULK, 512, 0), ep(0x00, BULK, 512, 0)]),
    );
    add(
        "storage-but-cbi-protocol",
        config(&[iface(0, 0, 2, 0x08, 0x06, 0x01), ep(0x81, BULK, 64, 0), ep(0x02, BULK, 64, 0)]),
    );
    add(
        "storage-but-not-scsi",
        config(&[iface(0, 0, 2, 0x08, 0x04, 0x50), ep(0x81, BULK, 64, 0), ep(0x02, BULK, 64, 0)]),
    );
    add(
        "uas-with-no-pipe-descriptors",
        config(&[
            iface(0, 0, 4, 0x08, 0x06, 0x62),
            ep(0x01, BULK, 512, 0),
            ep(0x82, BULK, 512, 0),
            ep(0x83, BULK, 512, 0),
            ep(0x04, BULK, 512, 0),
        ]),
    );

    // Wrong classes, as a stick's port might meet them.
    let pair = |c: u8, s: u8, p: u8| {
        config(&[iface(0, 0, 2, c, s, p), ep(0x81, BULK, 64, 0), ep(0x02, BULK, 64, 0)])
    };
    add(
        "class-hid-keyboard",
        config(&[
            iface(0, 0, 1, 0x03, 0x01, 0x01),
            vec![9, 0x21, 0x11, 0x01, 0, 1, 0x22, 63, 0],
            ep(0x81, INTERRUPT, 8, 10),
        ]),
    );
    add("class-hub", config(&[iface(0, 0, 1, 0x09, 0, 0), ep(0x81, INTERRUPT, 1, 12)]));
    add("class-audio", pair(0x01, 0x01, 0));
    add("class-cdc-ethernet", pair(0x02, 0x06, 0));
    add("class-smart-card", pair(0x0B, 0, 0));
    add("class-video", pair(0x0E, 0x01, 0));
    add("class-bluetooth", pair(0xE0, 0x01, 0x01));
    add("class-vendor", pair(0xFF, 0xFF, 0xFF));
    add("no-interface-at-all", config(&[ep(0x81, BULK, 64, 0)]));

    // Records that go on to the end of what is read.
    add("hid-interfaces-to-the-cap", repeated(0x03, 0x01, 0x01, INTERRUPT));
    add("vendor-interfaces-to-the-cap", repeated(0xFF, 0, 0, BULK));
    add("unknown-records-to-the-cap", {
        let n = (READ_CAP - 9) / 2;
        config(&vec![vec![2, 0x7F]; n])
    });
    add("companions-with-no-endpoint", {
        let mut r = vec![iface(0, 0, 2, 0x08, 0x06, 0x50)];
        r.extend(std::iter::repeat_n(companion(255, 31), 20));
        config(&r)
    });
    add("stick-behind-a-hostile-total", {
        let mut c = config(&[iface(0, 0, 0, 0xFF, 0, 0)]);
        c.extend(bot.concat());
        c
    });
    out
}

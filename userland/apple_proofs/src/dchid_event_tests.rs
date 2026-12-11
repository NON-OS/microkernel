// NONOS Operating System (AGPL-3.0-or-later)
//! What the HID transport of MTP says: an input report on interface 0 is an
//! event, on any other the report of its device; an init event names its
//! interface and yields its blocks up to the terminator or one that does
//! not fit; ready and GPIO events name an interface below 16; anything cut
//! short or on another channel or flag group is not an input report.

use crate::apple::dchid_event::*;
use crate::apple::dchid_frame::{Packet, CHANNEL_CMD, CHANNEL_REPORT};

fn sub(flags: u8, data: &[u8]) -> Vec<u8> {
    let mut b = vec![flags, 0, data.len() as u8, (data.len() >> 8) as u8, 0, 0, 0, 0];
    b.extend_from_slice(data);
    b
}

fn block(kind: u16, body: &[u8]) -> Vec<u8> {
    let mut b = kind.to_le_bytes().to_vec();
    b.extend((body.len() as u16).to_le_bytes());
    b.extend_from_slice(body);
    b
}

fn init(iface: u8, name: &str, more: bool, blocks: &[Vec<u8>]) -> Vec<u8> {
    let mut d = vec![EVENT_INIT, 0, 0, iface];
    let mut n = [0u8; 16];
    n[..name.len()].copy_from_slice(name.as_bytes());
    d.extend(n);
    d.extend([more as u8, 0]);
    blocks.iter().for_each(|b| d.extend(b));
    d
}

#[test]
fn interface_zero_carries_events_and_the_others_reports() {
    let ready = sub(0, &[EVENT_READY, 3]);
    let p = Packet { channel: CHANNEL_REPORT, seq: 0, iface: 0, body: &ready };
    assert_eq!(inbound(p), Some(Inbound::Event(Event::Ready { iface: 3 })));
    let keys = sub(0, &[1, 0, 4, 0, 0]);
    let p = Packet { iface: 2, body: &keys, ..p };
    assert_eq!(inbound(p), Some(Inbound::Report { iface: 2, data: &[1, 0, 4, 0, 0] }));
    assert_eq!(inbound(Packet { channel: CHANNEL_CMD, ..p }), None);
    let other_group = sub(0x40, &[1]);
    assert_eq!(inbound(Packet { body: &other_group, ..p }), None);
    let long = [0u8, 0, 9, 0, 0, 0, 0, 0, 1];
    assert_eq!(inbound(Packet { body: &long, ..p }), None, "a sub-header past its body");
}

#[test]
fn an_init_names_its_interface_and_yields_its_blocks_to_the_terminator() {
    let mut gpio = vec![0, 0, 7, 0];
    let mut gname = [0u8; 32];
    gname[..5].copy_from_slice(b"reset");
    gpio.extend(gname);
    let d = init(
        2,
        "multi-touch",
        false,
        &[
            block(0, &[5, 1, 9]),
            block(1, &gpio),
            block(7, b"Trackpad\0"),
            block(7, b"x"),
            block(2, &[]),
            block(0, &[1]),
        ],
    );
    let Some(Event::Init { iface, name, more, blocks }) = event(&d) else { panic!("no init") };
    assert_eq!((iface, name, more), (2, &b"multi-touch"[..], false));
    let got: Vec<Block> = blocks.collect();
    assert_eq!(
        got,
        [
            Block::Descriptor(&[5, 1, 9]),
            Block::GpioRequest { id: 7, name: b"reset" },
            Block::Product(Some(b"Trackpad")),
            Block::Product(None),
            Block::Terminator,
        ]
    );
    let cut = init(1, "kbd", true, &[block(0, &[1, 2, 3])]);
    let Some(Event::Init { blocks, .. }) = event(&cut[..cut.len() - 1]) else { panic!() };
    assert_eq!(blocks.count(), 0, "a block longer than what is left ends the blocks");
    let short_gpio = init(1, "kbd", false, &[block(1, &[0, 0, 1, 0])]);
    let Some(Event::Init { mut blocks, .. }) = event(&short_gpio) else { panic!() };
    assert_eq!(blocks.next(), Some(Block::Unknown(1)), "a GPIO request cut short");
}

#[test]
fn an_interface_past_15_or_a_field_cut_short_is_refused() {
    assert_eq!(event(&init(16, "x", false, &[])), None);
    assert_eq!(event(&init(1, "x", false, &[])[..21]), None);
    assert_eq!(event(&[EVENT_READY, 16]), None);
    assert_eq!(event(&[EVENT_READY]), None);
    assert_eq!(
        event(&[EVENT_GPIO_CMD, 1, 2, 0, 3]),
        Some(Event::Gpio { iface: 1, gpio: 2, cmd: 3 })
    );
    assert_eq!(event(&[EVENT_GPIO_CMD, 16, 2, 0, 3]), None);
    assert_eq!(event(&[EVENT_GPIO_CMD, 1, 2, 0]), None);
    assert_eq!(event(&[0x33]), Some(Event::Other(0x33)));
    assert_eq!(event(&[]), None);
}

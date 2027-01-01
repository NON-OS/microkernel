// NONOS Operating System (AGPL-3.0-or-later)
//! The SMC with the region of its shared buffer known: what each silent
//! key and the line of the trackpad are is asked once, one at a time, after
//! the first readings; no message is a write, whatever is asked for; and a
//! buffer out of its region leaves the readings as they were.

use crate::apple::smc::*;
use crate::apple::smc_infos::{Asked, Info, PAD_LINE};
use crate::apple::smc_keys::Key;
use crate::apple::smc_link::{Link, Told};
use crate::apple::smc_value::Value;
use crate::apple::{smc_first_read, smc_power};
use crate::asc_mailbox_tests::Model as Fifos;
use crate::smc_link_model::{Machine, PASS, RAM};

const REGION: (u64, u64) = (0x3_8de0_0000, 0x12_0000);
const LAST: u64 = REGION.0 + REGION.1 - SHARED_PAGE;

/// Steps for `passes`, each question about a key answered by `result`, or
/// not at all; the keys asked about, and what the link told of them.
fn run(
    link: &mut Link<&Fifos>,
    m: &Machine,
    from: u64,
    passes: u64,
    result: Option<u8>,
) -> (Vec<u32>, Vec<Asked>) {
    let (mut asked, mut told) = (Vec::new(), Vec::new());
    for pass in from..from + passes {
        for _ in 0..4 {
            let step = link.step(pass * PASS).expect("the link holds");
            told.extend(link.asked());
            if step == Told::Up && link.placed().is_some() {
                link.ask_infos();
            }
            if step == Told::Nothing {
                break;
            }
        }
        let came: Vec<_> = m.fifos.to_iop.borrow_mut().drain(..).collect();
        for (msg, at) in came {
            if at != u64::from(ENDPOINT) || msg as u8 != MSG_GET_KEY_INFO {
                m.fifos.to_iop.borrow_mut().push_back((msg, at));
                continue;
            }
            assert_eq!(msg >> 16 & 0xffff, 0, "no size, as macsmc.c asks");
            asked.push((msg >> 32) as u32);
            if let Some(r) = result {
                m.say((msg & 0xf000 | u64::from(r), at));
            }
        }
        m.serve();
    }
    (asked, told)
}

fn laptop(buffer: u64) -> Machine {
    let m = Machine::laptop();
    m.initialized.replace(vec![buffer]);
    m
}

const SILENT: [&[u8; 4]; 10] =
    [b"AC-i", b"BSFC", b"CHSC", b"B0TE", b"B0TF", b"B0AT", b"TB0T", b"TCHP", b"TW0P", b"TH0x"];

#[test]
fn the_line_of_the_pad_and_each_silent_key_are_asked_about_once() {
    for (result, refused) in [(0, None), (0x84, Some(0x84))] {
        let m = laptop(LAST);
        let mut link = m.wake().within(Some(REGION));
        let (asked, told) = run(&mut link, &m, 0, 3000, Some(result));
        let want: Vec<u32> = [PAD_LINE].into_iter().chain(SILENT.map(key)).collect();
        assert_eq!((link.placed(), &asked), (Some(LAST), &want));
        assert_eq!(told, want.iter().map(|&key| Asked { key, refused }).collect::<Vec<_>>());
        assert_eq!(link.got(Key::Percent), Some(Value::U8(57)), "the rounds go on");
        let all = m.asked.borrow();
        assert!(all.iter().all(|m| matches!(*m as u8, MSG_READ_KEY | MSG_INITIALIZE)));
    }
}

#[test]
fn a_question_never_answered_is_the_last_and_the_keys_are_read_on() {
    let m = laptop(REGION.0);
    let mut link = m.wake().within(Some(REGION));
    let (asked, told) = run(&mut link, &m, 0, 200, None);
    assert_eq!((asked, told), (vec![PAD_LINE], vec![]));
    m.smc.borrow_mut().set(b"MSLD", &[1]);
    run(&mut link, &m, 200, 50, None);
    assert_eq!(link.got(Key::Lid), Some(Value::U8(1)));
}

#[test]
fn a_buffer_out_of_its_region_or_across_pages_is_not_used() {
    let bad = [REGION.0 - SHARED_PAGE, LAST + 8, LAST + SHARED_PAGE, 0, u64::MAX];
    for at in bad.into_iter().chain([REGION.0 + 4, REGION.0 + 0x3008]) {
        let m = laptop(at);
        let mut link = m.wake().within(Some(REGION));
        let (asked, _) = run(&mut link, &m, 0, 200, Some(0));
        assert_eq!((link.placed(), asked.len()), (None, 0), "{at:#x}");
        assert_eq!(link.got(Key::Percent), Some(Value::U8(57)), "read without it");
    }
    let m = laptop(REGION.0 + 0x3000);
    let mut link = m.wake().within(Some(REGION));
    run(&mut link, &m, 0, 20, Some(0));
    assert_eq!(link.placed(), Some(REGION.0 + 0x3000), "the end of a page");
}

#[test]
fn a_region_in_ram_or_none_is_no_region() {
    for region in [Some((RAM.0, 0x12_0000)), Some((RAM.0 - 0x4000, 0x8000)), None] {
        let m = laptop(RAM.0);
        let mut link = m.wake().within(region);
        run(&mut link, &m, 0, 200, Some(0));
        assert_eq!(link.placed(), None);
    }
}

#[test]
fn no_key_of_an_smc_that_is_only_read_is_written() {
    let mut s = Smc::only_read(REGION);
    assert_eq!(s.inbound(REGION.0), Ok(Inbound::Ready { shmem_offset: 0 }));
    for k in [key(b"MBSE"), PAD_LINE, 0] {
        assert_eq!(s.write_key(k, 4), Err(SmcError::ReadOnly));
    }
    for cmd in (0..=u8::MAX).filter(|c| ![MSG_READ_KEY, MSG_GET_KEY_INFO].contains(c)) {
        assert_eq!(s.command(cmd, 0, 0, 0), Err(SmcError::ReadOnly), "{cmd:#x}");
    }
    for power in [smc_power::Power::Off, smc_power::Power::Restart] {
        let mut q = smc_power::Sequence::new(power);
        assert_eq!((q.next(&mut s), q.next(&mut s)), (None, None));
        assert_eq!(q.stage(), smc_power::Stage::Failed(SmcError::ReadOnly));
    }
    assert!(s.key_info(PAD_LINE).is_ok(), "and none of these held it busy");
}

#[test]
fn what_a_key_is_reads_as_a_line() {
    let info = Info::from_bytes([4, b'u', b'i', b'3', b'2', 0xd4]);
    assert_eq!((info.size, info.kind, info.flags), (4, key(b"ui32"), 0xd4));
    let line = |refused, b| {
        let asked = Asked { key: PAD_LINE, refused };
        smc_first_read::info(asked, || b).text().to_string()
    };
    assert_eq!(
        line(None, [4, b'u', b'i', b'3', b'2', 0xd4]),
        "key gP1c type ui32 flags 0xD4 size 0x04"
    );
    assert_eq!(
        line(None, [1, 0x1b, b'u', b'i', b'8', 0]),
        "key gP1c type ?ui8 flags 0x00 size 0x01"
    );
    assert_eq!(line(Some(0x84), [0; 6]), "key gP1c refused, result 0x84");
}

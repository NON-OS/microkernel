// NONOS Operating System (AGPL-3.0-or-later)
//! The SSD of the model machine read in sectors: any run of them is the run
//! on the disk, however the controller orders what it finishes, and a run
//! that is not wholly on the disk sends nothing.

use crate::ans_model::{Dev, Frames, Machine, BLOCKS};
use crate::ans_start_tests::{begin, T8132};
use crate::apple::ans_sectors::Sectors;
use crate::apple::ans_sectors_types::{ReadError, SLOTS};

pub type Disk<'a> = Sectors<Dev<'a>, Dev<'a>, Dev<'a>, Frames<'a>>;
pub const SECTORS: u64 = BLOCKS * 8;

/// A disk whose every sector starts with its own number and is else no zero.
pub fn image() -> Vec<u8> {
    let sector = |n: u64| {
        let mut s = [(n % 251) as u8 + 1; 512];
        s[..8].copy_from_slice(&n.to_le_bytes());
        s
    };
    (0..SECTORS).flat_map(sector).collect()
}

/// A clock a millisecond further at every look.
pub fn ticks() -> impl FnMut() -> u64 {
    let mut now = 0;
    move || {
        now += 1;
        now
    }
}

pub fn started(m: &Machine) -> Disk<'_> {
    *m.image.borrow_mut() = image();
    let mut d = Sectors::new(begin(m, T8132));
    assert!(d.sectors().is_none() && d.read(0, &mut [0; 512], ticks()).is_err(), "too early");
    assert_eq!(d.start(ticks()), Ok(()));
    d
}

fn same(d: &mut Disk, image: &[u8], sector: u64, sectors: usize, clock: impl FnMut() -> u64) {
    let mut to = vec![0xee; sectors * 512];
    assert_eq!(d.read(sector, &mut to, clock), Ok(()), "{sectors} from {sector}");
    assert!(to == image[sector as usize * 512..][..to.len()], "{sectors} from {sector}");
}

#[test]
fn any_run_of_sectors_is_the_run_on_the_disk() {
    let m = Machine::default();
    let mut d = started(&m);
    let image = image();
    assert_eq!(d.sectors(), Some(SECTORS));
    // Every place in a block to begin at, with ends about one and two blocks.
    for sectors in [1, 2, 7, 8, 9, 15, 16, 17, 25] {
        for sector in (0..8).chain(SECTORS - 7 - sectors..=SECTORS - sectors) {
            same(&mut d, &image, sector, sectors as usize, ticks());
        }
    }
    // More than every slot holds at once.
    for sector in [0, 3, SECTORS - 400] {
        same(&mut d, &image, sector, 400, ticks());
    }
}

#[test]
fn reads_finished_out_of_order_land_where_they_belong() {
    let m = Machine::default();
    let mut d = started(&m);
    m.hold.set(true);
    let most = std::cell::Cell::new(0);
    let mut now = 0;
    let clock = || {
        now += 1;
        let out = m.waiting.borrow().len();
        most.set(most.get().max(out));
        // Every slot is out, or nothing more is sent: the last goes first.
        if now % 20 == 0 && out > 0 {
            m.waiting.borrow_mut().rotate_right(1);
            m.finish_one();
        }
        now
    };
    same(&mut d, &image(), 5, 400, clock);
    assert_eq!(most.get(), SLOTS, "as many out as there are slots, never more");
}

#[test]
fn a_run_not_wholly_on_the_disk_sends_nothing() {
    let m = Machine::default();
    let mut d = started(&m);
    m.log.borrow_mut().clear();
    for bytes in [0, 1, 511, 513, 4095] {
        assert_eq!(d.read(0, &mut vec![0; bytes], ticks()), Err(ReadError::Length), "{bytes}");
    }
    for (sector, sectors) in [
        (SECTORS, 1),
        (SECTORS - 1, 2),
        (SECTORS - 8, 9),
        (0, SECTORS as usize + 1),
        (u64::MAX, 1),
        (u64::MAX - 7, 8),
        (1 << 61, 8),
    ] {
        let r = d.read(sector, &mut vec![0; sectors * 512], ticks());
        assert_eq!(r, Err(ReadError::Beyond), "{sectors} from {sector}");
    }
    assert!(m.log.borrow().is_empty(), "a register written");
}

#[test]
fn a_stop_gives_every_byte_back() {
    let m = Machine::default();
    let mut d = started(&m);
    same(&mut d, &image(), 1, 99, ticks());
    assert!(d.stop(ticks()));
    assert_eq!((d.sectors(), d.controller().memory().frames().out.len()), (None, 0));
    assert!(d.stop(ticks()), "twice");
}

// NONOS Operating System (AGPL-3.0-or-later)
//! Every request in sectors that is wholly on an SSD of any size, and every
//! part of it: the read sent for it stays on the SSD and in its memory, and
//! the bytes copied out are those asked for.

use crate::apple::ans_sectors_types::cut;

#[kani::proof]
fn a_cut_is_on_the_ssd_and_holds_what_was_asked_for() {
    let (sector, blocks): (u64, u64) = (kani::any(), kani::any());
    let (at, want): (u32, u32) = (kani::any(), kani::any());
    // As counts of sectors, so that bytes of them fit a slice.
    kani::assume(blocks <= u64::MAX / 4096 && at < want);
    let end = sector.checked_add(u64::from(want));
    kani::assume(end.is_some_and(|e| e <= blocks * 8));
    let c = cut(sector, at as usize * 512, want as usize * 512);

    assert!(c.bytes == 4096 || c.bytes == 8192, "one block or two");
    assert!(c.lba + c.bytes as u64 / 4096 <= blocks, "on the SSD");
    assert!(c.len > 0 && c.len % 512 == 0 && c.skip % 512 == 0);
    assert!(c.skip + c.len <= c.bytes, "in its memory");
    assert!(c.len <= (want - at) as usize * 512, "no more than is left");
    assert_eq!(c.lba * 8 + c.skip as u64 / 512, sector + u64::from(at), "the same sector");
}

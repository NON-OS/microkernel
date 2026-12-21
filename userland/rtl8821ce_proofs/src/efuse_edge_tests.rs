// NONOS Operating System (AGPL-3.0-or-later)
//! The de-shuffle at the edges of its map: a two-byte header whose second
//! byte is erased ends the map though its word-enable would skip every
//! word, and a block placed past the logical map is never written.

use crate::efuse::deshuffle;

#[test]
fn an_erased_second_header_byte_ends_the_map() {
    let mut phys = [0xffu8; 512];
    (phys[0], phys[1]) = (0x0F, 0xFF);
    phys[2] = 0x00; // after it, a block 0 header with every word present
    phys[3..11].copy_from_slice(&[1, 2, 3, 4, 5, 6, 7, 8]);
    let mut log = [0xffu8; 512];
    deshuffle(&phys, &mut log);
    assert!(log.iter().all(|&b| b == 0xff), "nothing past the end is read");
}

#[test]
fn a_block_past_the_logical_map_is_not_written() {
    let mut phys = [0xffu8; 512];
    (phys[0], phys[1]) = (0x0F, 0x80); // block 64: logical 512, one past the map
    phys[2..4].copy_from_slice(&[0xAB, 0xCD]);
    let mut log = [0xffu8; 512];
    deshuffle(&phys, &mut log);
    assert!(log.iter().all(|&b| b == 0xff));
}

// NONOS Operating System (AGPL-3.0-or-later)
//! The header of the carried image: found only by its exact magic, with a length
//! inside what iBoot loaded and no wrap.

use super::*;

#[test]
fn a_carried_image_lies_inside_what_iboot_loaded() {
    let mut h = [0u8; 16];
    assert_eq!(carry::find(0x1000, &h, u64::MAX), Ok(Carried::Nothing), "no header");
    for i in 0..8 {
        let mut near = h;
        near[..8].copy_from_slice(&carry::MAGIC);
        near[i] ^= 0x20;
        near[8] = 1;
        assert_eq!(carry::find(0x1000, &near, u64::MAX), Ok(Carried::Nothing), "magic byte {i}");
    }
    h[..8].copy_from_slice(&carry::MAGIC);
    let with = |len: u64| {
        let mut h = h;
        h[8..].copy_from_slice(&len.to_le_bytes());
        h
    };
    assert_eq!(
        carry::find(0x1000, &with(0x200), 0x1210),
        Ok(Carried::Image { at: 0x1010, len: 0x200 })
    );
    assert_eq!(carry::find(0x1000, &with(0x200), 0x120f), Err(CarryError::PastLoaded));
    assert_eq!(carry::find(0x1000, &with(0), u64::MAX), Err(CarryError::BadLength));
    assert_eq!(
        carry::find(0x1000, &with(carry::MAX_IMAGE + 1), u64::MAX),
        Err(CarryError::BadLength)
    );
    assert_eq!(
        carry::find(0x1000, &with(carry::MAX_IMAGE), 0x1010 + carry::MAX_IMAGE),
        Ok(Carried::Image { at: 0x1010, len: carry::MAX_IMAGE })
    );
    assert_eq!(
        carry::find(u64::MAX - 8, &with(1), u64::MAX),
        Err(CarryError::PastLoaded),
        "no wrap"
    );
    assert_eq!(
        carry::find(u64::MAX - 40, &with(64), u64::MAX),
        Err(CarryError::PastLoaded),
        "no wrap"
    );
}

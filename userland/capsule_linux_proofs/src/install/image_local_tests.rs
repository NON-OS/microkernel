//! An image install with no mirror: every chunk kept installs; a chunk or the
//! list missing is the refusal of an image built without a mirror; a kept
//! chunk that is no longer its digest is dropped, fetched when a mirror
//! is there, and the install refused when none is.

use nonos_app_image::{chunk_list, ChunkList};

use super::image_local::{chunk, mirror_if_needed, needs_mirror};

const CHUNK: u32 = 65536;

/// An image of three and a bit chunks, its list and its pin.
fn image() -> (Vec<u8>, Vec<u8>, [u8; 32]) {
    let img: Vec<u8> = (0..(3 * CHUNK as usize + 100)).map(|i| (i * 7 + i / 251) as u8).collect();
    let list = chunk_list(&img, CHUNK).unwrap();
    let pin = *blake3::hash(&list).as_bytes();
    (img, list, pin)
}

fn piece(img: &[u8], list: &ChunkList, i: usize) -> Vec<u8> {
    let r = list.range(i).unwrap();
    img[r.start as usize..r.end as usize].to_vec()
}

type Fetch = fn() -> Option<Vec<u8>>;

#[test]
fn every_chunk_kept_and_no_mirror_installs_the_image_whole() {
    let (img, raw, pin) = image();
    let list = ChunkList::parse(&raw, &pin).unwrap();
    assert!(!needs_mirror(true, list.count(), list.count()));
    assert_eq!(mirror_if_needed(false, None::<()>), Ok(None));
    let mut out = Vec::new();
    for i in 0..list.count() {
        out.extend(chunk::<Fetch>(&list, i, Some(piece(&img, &list, i)), None).unwrap());
    }
    assert_eq!(out, img);
}

#[test]
fn a_chunk_missing_with_no_mirror_is_the_old_refusal() {
    let (_, raw, pin) = image();
    let list = ChunkList::parse(&raw, &pin).unwrap();
    assert!(needs_mirror(true, list.count() - 1, list.count()));
    assert_eq!(mirror_if_needed(true, None::<()>), Err(()));
    assert_eq!(chunk::<Fetch>(&list, 2, None, None), None);
}

#[test]
fn the_list_not_kept_with_no_mirror_is_the_old_refusal() {
    assert!(needs_mirror(false, 4, 4));
    assert_eq!(mirror_if_needed(true, None::<()>), Err(()));
    assert_eq!(mirror_if_needed(true, Some(7)), Ok(Some(7)));
}

#[test]
fn a_kept_chunk_that_changed_is_dropped_and_with_no_mirror_refused() {
    let (img, raw, pin) = image();
    let list = ChunkList::parse(&raw, &pin).unwrap();
    let mut bad = piece(&img, &list, 1);
    bad[10] ^= 1;
    assert_eq!(chunk::<Fetch>(&list, 1, Some(bad.clone()), None), None);
    // A mirror brings the right bytes in its place, and never wrong ones.
    let good = piece(&img, &list, 1);
    let g = good.clone();
    assert_eq!(chunk(&list, 1, Some(bad.clone()), Some(move || Some(g))), Some(good));
    assert_eq!(chunk(&list, 1, Some(bad.clone()), Some(move || Some(bad))), None);
}

#[test]
fn a_kept_chunk_is_never_one_of_another_place_or_length() {
    let (img, raw, pin) = image();
    let list = ChunkList::parse(&raw, &pin).unwrap();
    assert_eq!(chunk::<Fetch>(&list, 0, Some(piece(&img, &list, 1)), None), None);
    let last = list.count() - 1;
    let mut long = piece(&img, &list, last);
    long.push(0);
    assert_eq!(chunk::<Fetch>(&list, last, Some(long), None), None);
    assert_eq!(chunk::<Fetch>(&list, list.count(), Some(Vec::new()), None), None);
}

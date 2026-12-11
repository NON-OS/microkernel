//! Fetching every chunk an image install does not already keep: over the
//! mixnet by the window of named streams, on the fast route in batches,
//! each chunk held to the digest of the signed list before it is kept.

use alloc::vec::Vec;

use nonos_app_image::{next, ChunkList};

use super::super::Why;
use super::cache;
use super::fetch::{self, Mirror};
use super::named::image_path;
use super::route_pick::{width, Route};
use super::route_use::reach;
use super::run::{refused, say};
use super::sched::Sched;

/// Asks for one chunk, after the first, when a stream breaks.
const AGAIN: usize = 3;

/// Every chunk not kept, fetched in order, `width` at a time, each held to
/// its digest and kept: on the mixnet by the window of named streams
/// (window.rs), on the fast route in batches. One that does not come after
/// its asks ends the install; those that came stay for the next one.
pub(super) fn fetch_missing(m: &Mirror, pin: &[u8; 32], list: &ChunkList) -> Result<(), Why> {
    let mut held: Vec<bool> = (0..list.count()).map(|i| cache::present(pin, list, i)).collect();
    let kept = held.iter().filter(|h| **h).count();
    if kept > 0 {
        say(&alloc::format!("{kept} of {} chunks already here", list.count()));
    }
    if kept < list.count() {
        reach(m)?;
    }
    if m.route == Route::Mixnet {
        let mut sched = Sched::new(held, width(m.route));
        return match super::window::fetch(m, pin, list, &image_path(pin), &mut sched) {
            true => Ok(()),
            false => Err(refused("its chunks stopped coming; what came is kept for the next try")),
        };
    }
    let mut misses = 0;
    loop {
        let mut batch = Vec::new();
        while let Some(i) = next(&held, &batch, width(m.route)) {
            batch.push(i);
        }
        if batch.is_empty() {
            return Ok(());
        }
        let ranges: Vec<_> = batch.iter().filter_map(|i| list.range(*i)).collect();
        let got = fetch::many(m, &image_path(pin), &ranges, list.total);
        let mut came = false;
        for (i, bytes) in batch.iter().zip(got) {
            if let Some(b) = bytes.filter(|b| list.holds(*i, b)) {
                // One the store would not take is fetched again when it is read.
                let _ = cache::keep_chunk(pin, *i, &b);
                (held[*i], came) = (true, true);
            }
        }
        misses = if came { 0 } else { misses + 1 };
        if misses > AGAIN {
            return Err(refused("its chunks stopped coming; what came is kept for the next try"));
        }
    }
}

/// Chunk `i` fetched now, when it was not kept or is no longer its digest.
pub(super) fn fetched(m: &Mirror, pin: &[u8; 32], list: &ChunkList, i: usize) -> Option<Vec<u8>> {
    let r = list.range(i)?;
    let b = (0..=AGAIN).find_map(|_| {
        fetch::chunk(m, &image_path(pin), &r, list.total).filter(|b| list.holds(i, b))
    })?;
    cache::keep_chunk(pin, i, &b);
    Some(b)
}

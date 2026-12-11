// NONOS Operating System (AGPL-3.0-or-later)
//! A device behind a DART the first stage left out (one of several DART
//! windows: USB, the video encoder, ISP, ANE) gets no DMA at all. The stage
//! writes no such DART into the tree of the kernel, so whatever phandle the
//! device `iommus` names is no DART in service: the claim is refused with
//! that reason, never left unconfined, whatever its streams.

use crate::hardware::broker::described::{DescribedIommus, MAX_DESCRIBED_STREAMS};
use crate::verdict::{verdict, Verdict};

/// The DARTs in service: the stage phandles from 0x100, and the left-out
/// node would-be phandle is none of them.
const IN_SERVICE: [u32; 3] = [0x100, 0x101, 0x102];
const LEFT_OUT: u32 = 0x1ff;

#[test]
fn a_device_behind_a_left_out_dart_is_refused_dma_never_unconfined() {
    let in_service = |u: u32| IN_SERVICE.contains(&u);
    for count in 1..=MAX_DESCRIBED_STREAMS as u8 {
        let mut sids = [0u32; MAX_DESCRIBED_STREAMS];
        sids.iter_mut().enumerate().for_each(|(i, s)| *s = i as u32);
        let d = DescribedIommus::Streams { unit: LEFT_OUT, sids, count };
        let got = verdict(&d, in_service, |_| true);
        assert_eq!(got, Verdict::Refuse(b"refused: its IOMMU is not one in service"));
    }
}

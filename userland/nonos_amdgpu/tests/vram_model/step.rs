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

use super::card::Card;
use super::reference::Reference;
use nonos_amdgpu::vram::{Owner, Vram, VramError, PAGE};

#[derive(Clone, Copy, Debug)]
pub enum Op {
    Alloc { owner: u32, size: u64, align: u64 },
    /// `fail`: the card clear faults this time.
    Free { owner: u32, id: u64, fail: bool },
}

/// The real allocator, the card it manages, and the reference, in step.
#[derive(Clone)]
pub struct World<const N: usize> {
    pub vram: Vram<N>,
    pub card: Card,
    pub reference: Reference,
}

impl<const N: usize> World<N> {
    pub fn new(base: u64, pages: usize) -> World<N> {
        let mut card = Card::dirty(base, pages);
        let vram = Vram::new(base, pages as u64 * PAGE, &mut card).expect("range");
        World { vram, card, reference: Reference::new(base, pages, N) }
    }

    /// Applies `op` to both allocators and checks they agree, that a new
    /// region reads zero, and that every page nobody holds reads zero.
    pub fn apply(&mut self, op: Op) {
        match op {
            Op::Alloc { owner, size, align } => {
                let got = self.vram.alloc(Owner(owner), size, align);
                let want = self.reference.alloc(Owner(owner), size, align);
                match (got, want) {
                    (Ok(a), Ok((offset, id))) => {
                        assert_eq!((a.offset, a.id, a.size, a.owner), (offset, id, size, Owner(owner)), "{op:?}");
                        assert!(self.card.read(a.offset, a.size).iter().all(|b| *b == 0), "{op:?}: handed out unzeroed");
                        self.card.write(a.offset, a.size, owner as u8 + 1);
                    }
                    (got, want) => assert_eq!(got.map(|a| (a.offset, a.id)), want, "{op:?}"),
                }
            }
            Op::Free { owner, id, fail } => {
                self.card.fail = fail;
                let got = self.vram.free(Owner(owner), id, &mut self.card);
                let want = self.reference.check_free(Owner(owner), id);
                match (got, want) {
                    (Ok(()), Ok(pages)) => self.reference.commit_free(&pages),
                    (Err(VramError::ClearFailed { .. }), Ok(_)) => assert!(fail, "{op:?}"),
                    (got, want) => assert_eq!(got, want.map(|_| ()), "{op:?}"),
                }
                self.card.fail = false;
            }
        }
        self.check();
    }

    fn check(&self) {
        let live = self.vram.live();
        for pair in live.windows(2) {
            assert!(pair[0].end() <= pair[1].offset, "overlap or out of order: {pair:?}");
        }
        for a in live {
            assert!(a.offset >= self.vram.base() && a.end() <= self.vram.base() + self.vram.size());
            assert_eq!(a.offset % PAGE, 0);
            assert!(self.card.read(a.offset, a.size).iter().all(|b| *b == a.owner.0 as u8 + 1));
        }
        assert_eq!(self.vram.used() / PAGE, self.reference.pages.iter().flatten().count() as u64);
        for (p, held) in self.reference.pages.iter().enumerate() {
            if held.is_none() {
                assert_eq!(self.card.pages[p], 0, "free page {p} not zero");
            }
        }
    }
}

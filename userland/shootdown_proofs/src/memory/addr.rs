// NONOS Operating System (AGPL-3.0-or-later)
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct VirtAddr(u64);
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct PhysAddr(u64);

impl VirtAddr {
    pub const fn new(at: u64) -> Self {
        Self(at)
    }
    pub const fn as_u64(self) -> u64 {
        self.0
    }
}

impl PhysAddr {
    pub const fn new(at: u64) -> Self {
        Self(at)
    }
    pub const fn as_u64(self) -> u64 {
        self.0
    }
}

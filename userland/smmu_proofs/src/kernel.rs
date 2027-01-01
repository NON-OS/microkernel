// NONOS Operating System (AGPL-3.0-or-later)
//! What the driver reaches outside itself, at the paths it names.

pub mod arch {
    pub mod aarch64 {
        pub mod boot_cell {
            pub use spin::Once as BootOnce;
        }
        pub mod gic {
            pub fn configure_spi(_: u32, _edge: bool) -> Result<(), ()> {
                Ok(())
            }
            pub fn register_irq_handler(_: u32, _: fn(u32)) -> Result<(), ()> {
                Ok(())
            }
            pub fn enable_irq(_: u32) {}
        }
        pub mod mmu {
            pub mod pointer {
                pub use crate::bench::{mapped, ram};
            }
        }
    }
    pub mod fdt {
        pub mod find {
            pub mod smmu {
                #[derive(Clone, Copy)]
                pub struct SmmuInfo {
                    pub base: u64,
                    pub size: u64,
                    pub phandle: u32,
                    pub coherent: bool,
                    pub eventq_intid: u32,
                    pub gerror_intid: u32,
                }
                #[derive(Clone, Copy)]
                pub struct IommuMap;

                impl IommuMap {
                    pub fn stream_id(&self, _rid: u16, _phandle: u32) -> Option<u32> {
                        None
                    }
                }
            }
        }
    }
}

pub mod sys {
    pub mod serial {
        pub fn println(_: &[u8]) {}

        /// A line of the log nobody reads.
        pub struct Line;

        impl Line {
            pub fn new() -> Self {
                Line
            }
            pub fn str(&mut self, _: &[u8]) -> &mut Self {
                self
            }
            pub fn dec(&mut self, _: u64) -> &mut Self {
                self
            }
            pub fn hex(&mut self, _: u64) -> &mut Self {
                self
            }
            pub fn end(&mut self) {}
        }
    }
}

pub mod log {
    macro_rules! line {
        ($($t:tt)*) => { eprintln!($($t)*) };
    }
    pub(crate) use line as warn;
}
